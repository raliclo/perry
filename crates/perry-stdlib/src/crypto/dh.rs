//! `createDiffieHellman`, `getDiffieHellman` and the groups they name, with
//! node's argument checks: nothing falls back to another modulus or generator.
use super::*;
use perry_runtime::fs::validate::{is_numeric, throw_error_with_code, throw_type_error_with_code};
use perry_runtime::validators::{throw_invalid_arg_type, validate_int32};

const DEFAULT_GENERATOR: i32 = 2;
/// The modulus sizes OpenSSL generates parameters for.
const MODULUS_BITS: std::ops::RangeInclusive<i32> = 512..=10_000;
const BYTE_SOURCE: &str =
    "one of type number or string or an instance of ArrayBuffer, Buffer, TypedArray, or DataView";

enum Generator {
    Number(i32),
    /// Big-endian, without leading zero bytes.
    Bytes(Vec<u8>),
}

/// `createDiffieHellman(sizeOrKey, keyEncoding?, generator?, generatorEncoding?)`.
#[unsafe(no_mangle)]
pub unsafe extern "C-unwind" fn js_crypto_create_diffie_hellman(
    size_or_key: f64,
    key_encoding: f64,
    generator: f64,
    generator_encoding: f64,
) -> f64 {
    let size = if is_numeric(JSValue::from_bits(size_or_key.to_bits())) {
        Some(validate_int32(size_or_key, "sizeOrKey", i32::MIN, i32::MAX))
    } else if is_text(size_or_key) || is_byte_source(size_or_key) {
        None
    } else {
        throw_invalid_arg_type("sizeOrKey", BYTE_SOURCE, size_or_key)
    };
    // As in node, a truthy value in the encoding's place that names none is the
    // generator, and the next argument its encoding.
    let key_tag = encoding_name(key_encoding);
    let (key_tag, generator, generator_encoding) =
        if perry_runtime::value::js_is_truthy(key_encoding) != 0 && key_tag.is_none() {
            (EncodingTag(0), key_encoding, generator)
        } else {
            let key_tag = key_tag.unwrap_or(EncodingTag(0));
            (key_tag, generator, generator_encoding)
        };
    let generator = generator_argument(generator, generator_encoding);
    let bad_generator = match &generator {
        Generator::Number(number) => *number < 2,
        Generator::Bytes(bytes) => bytes.is_empty() || bytes == &[1],
    };
    let prime = match size {
        None => without_leading_zeros(&argument_bytes(size_or_key, key_tag)),
        Some(bits) => {
            if bits < 2 {
                throw_dh_error("0280007E", "modulus too small", "MODULUS_TOO_SMALL");
            }
            let Generator::Number(number) = generator else {
                throw_type_error_with_code(
                    "Second argument must be an int32",
                    "ERR_INVALID_ARG_TYPE",
                );
            };
            // A generated modulus depends on the generator, so it is checked first.
            if bad_generator {
                throw_dh_error("02800065", "bad generator", "BAD_GENERATOR");
            }
            generate_modulus(bits, number).unwrap_or_else(|| {
                throw_type_error_with_code("Invalid DH parameters", "ERR_INVALID_ARG_VALUE")
            })
        }
    };
    if bad_generator {
        drop(prime);
        throw_dh_error("02800065", "bad generator", "BAD_GENERATOR");
    }
    let generator = match generator {
        Generator::Number(number) => without_leading_zeros(&number.to_be_bytes()),
        Generator::Bytes(bytes) => bytes,
    };
    dh_handle(prime, generator)
}

/// `getDiffieHellman(name)`: an RFC 2409 / RFC 3526 group, in any case.
#[unsafe(no_mangle)]
pub unsafe extern "C-unwind" fn js_crypto_get_diffie_hellman(name: f64) -> f64 {
    let Some(name) = js_string_bytes(name.to_bits()) else {
        throw_type_error_with_code("Group name must be a string", "ERR_INVALID_ARG_TYPE");
    };
    let Some(prime) = group_prime(&String::from_utf8_lossy(&name)) else {
        drop(name);
        throw_error_with_code("Unknown DH group", "ERR_CRYPTO_UNKNOWN_DH_GROUP");
    };
    dh_handle(prime, vec![DEFAULT_GENERATOR as u8])
}

fn dh_handle(prime: Vec<u8>, generator: Vec<u8>) -> f64 {
    crate::crypto::install_at_birth();
    let handle: Handle = register_handle(DiffieHellmanHandle {
        prime,
        generator,
        private_key: std::sync::Mutex::new(None),
        public_key: std::sync::Mutex::new(None),
    });
    perry_runtime::value::js_nanbox_pointer(handle as i64)
}

/// Node keeps an empty or zero prime until a method reads it.
pub(super) fn require_modulus(prime: &[u8]) {
    if prime.is_empty() {
        throw_error_with_code("p is null", "ERR_CRYPTO_INVALID_STATE");
    }
}

fn is_text(value: f64) -> bool {
    JSValue::from_bits(value.to_bits()).is_any_string()
}

fn is_byte_source(value: f64) -> bool {
    unsafe { super::mac::buffer_source_bytes(value) }.is_some()
}

/// The encoding `value` names; "buffer" reads a string as UTF-8.
pub(super) unsafe fn encoding_name(value: f64) -> Option<EncodingTag> {
    let name = string_from_jsvalue(value.to_bits())?;
    if name == "buffer" {
        return Some(EncodingTag(0));
    }
    encoding_tag_from_name(&name.to_ascii_lowercase())
}

pub(super) unsafe fn argument_bytes(value: f64, tag: EncodingTag) -> Vec<u8> {
    match js_string_bytes(value.to_bits()) {
        Some(text) => decode_string_bytes_with_tag(&text, tag),
        None => super::mac::buffer_source_bytes(value).unwrap_or_default(),
    }
}

unsafe fn generator_argument(value: f64, encoding: f64) -> Generator {
    if perry_runtime::value::js_is_truthy(value) == 0 {
        return Generator::Number(DEFAULT_GENERATOR);
    }
    if is_numeric(JSValue::from_bits(value.to_bits())) {
        return Generator::Number(validate_int32(value, "generator", i32::MIN, i32::MAX));
    }
    if !is_text(value) && !is_byte_source(value) {
        throw_invalid_arg_type("generator", BYTE_SOURCE, value);
    }
    let tag =
        encoding_name(encoding).unwrap_or_else(|| match string_from_jsvalue(encoding.to_bits()) {
            Some(name) if is_text(value) && !name.is_empty() => throw_unknown_encoding(&name),
            _ => EncodingTag(0),
        });
    Generator::Bytes(without_leading_zeros(&argument_bytes(value, tag)))
}

fn without_leading_zeros(bytes: &[u8]) -> Vec<u8> {
    let start = bytes.iter().position(|&b| b != 0).unwrap_or(bytes.len());
    bytes[start..].to_vec()
}

/// The error OpenSSL queues for a bad DH parameter, as node throws it.
unsafe fn throw_dh_error(id: &str, reason: &str, code: &str) -> ! {
    const LIBRARY: &str = "Diffie-Hellman routines";
    let message = format!("error:{id}:{LIBRARY}::{reason}");
    let scope = perry_runtime::gc::RuntimeHandleScope::new();
    let message = js_string_from_bytes(message.as_ptr(), message.len() as u32);
    let error = perry_runtime::error::CoreError::error(message).root(&scope);
    let code = format!("ERR_OSSL_DH_{code}");
    for (name, value) in [
        (&b"library"[..], LIBRARY),
        (b"reason", reason),
        (b"code", &code),
    ] {
        let object = perry_runtime::value::js_nanbox_get_pointer(error.value());
        set_object_string_field(object as *mut ObjectHeader, name, value);
    }
    perry_runtime::exception::throw_core(error.error())
}

/// A safe prime of `bits` bits for which `generator` generates the subgroup of
/// prime order, by the congruences of OpenSSL's `DH_generate_parameters_ex`.
#[cfg(not(target_os = "wasi"))]
fn generate_modulus(bits: i32, generator: i32) -> Option<Vec<u8>> {
    use openssl_sys as ffi;
    if !MODULUS_BITS.contains(&bits) {
        return None;
    }
    let (add, rem) = match generator {
        2 => (24, 23),
        5 => (60, 59),
        _ => (12, 11),
    };
    let mut out = vec![0; (bits as usize).div_ceil(8)];
    unsafe {
        let numbers = [ffi::BN_new(), ffi::BN_new(), ffi::BN_new()];
        let [prime, modulus, remainder] = numbers;
        let generated = numbers.iter().all(|number| !number.is_null())
            && ffi::BN_set_word(modulus, add) == 1
            && ffi::BN_set_word(remainder, rem) == 1
            && ffi::BN_generate_prime_ex(prime, bits, 1, modulus, remainder, std::ptr::null_mut())
                == 1
            && ffi::BN_bn2binpad(prime, out.as_mut_ptr(), out.len() as i32) > 0;
        for number in numbers {
            ffi::BN_free(number);
        }
        generated.then_some(out)
    }
}

/// WASI has no OpenSSL: the smallest named group of at least `bits` bits.
#[cfg(target_os = "wasi")]
fn generate_modulus(bits: i32, _generator: i32) -> Option<Vec<u8>> {
    if !MODULUS_BITS.contains(&bits) {
        return None;
    }
    let (name, ..) = GROUPS.iter().find(|(_, size, _)| *size >= bits as usize)?;
    group_prime(name)
}

/// The groups' names, sizes in bits, and the constant each prime adds to pi.
const GROUPS: [(&str, usize, u32); 8] = [
    ("modp1", 768, 149_686),
    ("modp2", 1024, 129_093),
    ("modp5", 1536, 741_804),
    ("modp14", 2048, 124_476),
    ("modp15", 3072, 1_690_314),
    ("modp16", 4096, 240_904),
    ("modp17", 6144, 929_484),
    ("modp18", 8192, 4_743_158),
];

/// RFC 3526's formula: `2^n - 2^(n-64) - 1 + 2^64 * (floor(2^(n-130) pi) + c)`.
fn group_prime(name: &str) -> Option<Vec<u8>> {
    let (_, bits, constant) = GROUPS
        .iter()
        .find(|(group, ..)| group.eq_ignore_ascii_case(name))?;
    let power_of_two = |n: usize| -> RsaBigUint { RsaBigUint::from(1u8) << n };
    let middle: RsaBigUint = (shifted_pi(bits - 130) + RsaBigUint::from(*constant)) << 64usize;
    let prime = power_of_two(*bits) - power_of_two(bits - 64) - RsaBigUint::from(1u8) + middle;
    Some(prime.to_bytes_be())
}

/// `floor(2^bits * pi)`, by Machin's formula.
fn shifted_pi(bits: usize) -> RsaBigUint {
    const GUARD_BITS: usize = 64;
    let one = RsaBigUint::from(1u8) << (bits + GUARD_BITS);
    let arctan_of_inverse = |x: u32| -> RsaBigUint {
        let mut power: RsaBigUint = &one / x;
        let (mut added, mut subtracted) = (power.clone(), RsaBigUint::default());
        for n in 1u32.. {
            power /= x * x;
            if power == RsaBigUint::default() {
                break;
            }
            let term = &power / (2 * n + 1);
            if n % 2 == 0 {
                added += term;
            } else {
                subtracted += term;
            }
        }
        added - subtracted
    };
    (arctan_of_inverse(5) * 16u32 - arctan_of_inverse(239) * 4u32) >> GUARD_BITS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn named_groups_are_the_rfc_primes() {
        let modp2 = perry_hex::decode(concat!(
            "FFFFFFFFFFFFFFFFC90FDAA22168C234C4C6628B80DC1CD1",
            "29024E088A67CC74020BBEA63B139B22514A08798E3404DD",
            "EF9519B3CD3A431B302B0A6DF25F14374FE1356D6D51C245",
            "E485B576625E7EC6F44C42E9A637ED6B0BFF5CB6F406B7ED",
            "EE386BFB5A899FA5AE9F24117C4B1FE649286651ECE65381",
            "FFFFFFFFFFFFFFFF"
        ))
        .unwrap();
        assert_eq!(group_prime("MODP2").unwrap(), modp2);
        // The last bytes depend on every digit of pi and on the constant.
        for (name, end) in [
            ("modp1", "f44c42e9a63a3620ffffffffffffffff"),
            ("modp5", "f1746c08ca237327ffffffffffffffff"),
            ("modp14", "15728e5a8aacaa68ffffffffffffffff"),
            ("modp18", "60c980dd98edd3dfffffffffffffffff"),
        ] {
            let prime = group_prime(name).unwrap();
            assert_eq!(perry_hex::encode(&prime[prime.len() - 16..]), end, "{name}");
        }
        assert_eq!(group_prime("modp3"), None);
    }

    #[test]
    fn a_generated_modulus_has_the_size_asked_for() {
        for generator in [2, 5, 7] {
            let prime = generate_modulus(512, generator).unwrap();
            assert_eq!(prime.len(), 64);
            assert_ne!(prime[0] & 0x80, 0);
            assert_eq!(prime[63] % 4, 3, "a safe prime");
        }
        for bits in [2, 511, 10_001] {
            assert_eq!(generate_modulus(bits, 2), None, "{bits}");
        }
    }
}
