//! Keys in the encodings node's options name: what `generateKeyPair` and
//! `KeyObject.export` write, and the DER that `createPrivateKey` and
//! `createPublicKey` read.
use super::*;
use perry_runtime::fs::validate::throw_error_with_code;
use perry_runtime::gc::RuntimeHandle;
use perry_runtime::validators::throw_invalid_arg_value;

fn refuse(name: &str, value: JSValue) -> ! {
    let received = unsafe { super::mac::inspected(f64::from_bits(value.bits())) };
    throw_invalid_arg_value(name, "is invalid", &received)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum KeyFormat {
    Pem,
    Der,
    Jwk,
}

/// Throws for a `publicKeyEncoding` or `privateKeyEncoding` that names no
/// encoding of a `key_type` key ("rsa", "ec", ...), in node's order. The
/// encryption options are `private_pem_for_encoding`'s to check.
pub(super) unsafe fn validate_keygen_encodings(key_type: &str, options: f64) {
    let scope = perry_runtime::gc::RuntimeHandleScope::new();
    let options = scope.root_nanbox_f64(options);
    for (side, public) in [("publicKeyEncoding", true), ("privateKeyEncoding", false)] {
        let encoding = object_field_value(options.get_nanbox_f64().to_bits(), side.as_bytes());
        if encoding.is_undefined() || encoding.is_null() {
            continue;
        }
        let encoding_name = format!("options.{side}");
        let encoding = scope.root_nanbox_f64(f64::from_bits(encoding.bits()));
        let value = JSValue::from_bits(encoding.get_nanbox_f64().to_bits());
        if !value.is_pointer()
            || js_is_function(encoding.get_nanbox_f64())
            || perry_runtime::symbol::js_is_symbol(encoding.get_nanbox_f64()) != 0
        {
            refuse(&encoding_name, value);
        }
        // Node destructures the encoding as the "options" of a second check.
        perry_runtime::validators::validate_object(encoding.get_nanbox_f64(), "options");
        read_encoding(&encoding_name, &encoding, public, key_type);
    }
}

/// The `format` and `type` an encoding bag names for a `key_type` key. Any
/// other request throws as node's `parseKeyEncoding` does.
unsafe fn read_encoding(
    options_name: &str,
    encoding: &RuntimeHandle<'_>,
    public: bool,
    key_type: &str,
) -> (KeyFormat, &'static str) {
    let field = |name: &[u8]| object_field_value(encoding.get_nanbox_f64().to_bits(), name);
    let format = field(b"format");
    let format_name = string_from_jsvalue(format.bits()).unwrap_or_default();
    let key_format = match format_name.as_str() {
        "pem" => KeyFormat::Pem,
        "der" => KeyFormat::Der,
        "jwk" => KeyFormat::Jwk,
        "raw-public" if public => unsupported_format(&format_name),
        "raw-private" | "raw-seed" if !public => unsupported_format(&format_name),
        _ => refuse(&format!("{options_name}.format"), format),
    };
    let encoding_type = field(b"type");
    let key_type = match string_from_jsvalue(encoding_type.bits()).as_deref() {
        None if encoding_type.is_undefined() && key_format == KeyFormat::Jwk => "",
        Some("pkcs1") if key_type != "rsa" => incompatible("pkcs1", "RSA"),
        Some("sec1") if !public && key_type != "ec" => incompatible("sec1", "EC"),
        Some("pkcs1") => "pkcs1",
        Some("spki") if public => "spki",
        Some("pkcs8") if !public => "pkcs8",
        Some("sec1") if !public => "sec1",
        _ => refuse(&format!("{options_name}.type"), encoding_type),
    };
    (key_format, key_type)
}

/// The key a KeyObject holds as `text`, in the encoding a bag asks for: a PEM
/// string, a Buffer of DER, or a JWK. `options_name` is node's spelling of the
/// bag. Reading it can run a getter, so a caller roots what it holds.
pub(crate) unsafe fn encoded_key(
    text: &str,
    public: bool,
    asym_type: u8,
    encoding: &RuntimeHandle<'_>,
    options_name: &str,
) -> f64 {
    let key_type = match asym_type {
        1 => "rsa",
        ASYM_EC_P256 | ASYM_EC_P384 | ASYM_EC_P521 | ASYM_EC_K256 => "ec",
        _ => "",
    };
    let (format, encoding_type) = read_encoding(options_name, encoding, public, key_type);
    let options = || encoding.get_nanbox_f64();
    if format == KeyFormat::Jwk {
        let kind = if public {
            KeyKind::Public
        } else {
            KeyKind::Private
        };
        let key = js_string_from_bytes(text.as_ptr(), text.len() as u32);
        mark_keyobject_string(key, kind, asym_type);
        return crate::webcrypto::js_webcrypto_key_object_export_jwk(nanbox_str(key), options());
    }
    if format == KeyFormat::Der && matches!(encoding_type, "pkcs1" | "sec1") {
        let cipher = object_field_value(options().to_bits(), b"cipher");
        if !public && !cipher.is_undefined() && !cipher.is_null() {
            throw_error_with_code(
                &format!("The selected key encoding {encoding_type} does not support encryption."),
                "ERR_CRYPTO_INCOMPATIBLE_KEY_OPTIONS",
            );
        }
    }
    let Some(mut pem) = pem_in_encoding(text, public, encoding_type) else {
        throw_error_with_code(
            "The key cannot be encoded",
            "ERR_CRYPTO_UNSUPPORTED_OPERATION",
        );
    };
    if !public {
        pem = private_pem_for_encoding(pem, options().to_bits(), options_name);
    }
    if format == KeyFormat::Pem {
        return nanbox_str(js_string_from_bytes(pem.as_ptr(), pem.len() as u32));
    }
    let der = pkcs8::der::pem::decode_vec(pem.as_bytes()).map(|(_, der)| Zeroizing::new(der));
    let der = der.expect("a PEM this module wrote");
    perry_runtime::buffer::bytes::from_slice(perry_runtime::buffer::bytes::Brand::Buffer, &der)
}

/// `text` as PEM in `encoding_type`, whatever form the key was imported from.
pub(super) fn pem_in_encoding(text: &str, public: bool, encoding_type: &str) -> Option<String> {
    use rsa::pkcs1::{EncodeRsaPrivateKey as _, EncodeRsaPublicKey as _};
    use rsa::pkcs8::EncodePrivateKey as _;
    let lf = pkcs8::der::pem::LineEnding::LF;
    if let Some(pem) = curve25519_pem_from_surrogate(text) {
        return Some(pem);
    }
    if public {
        if let Some(key) = parse_ec_public_key_pem(text) {
            return key.to_public_key_pem();
        }
        return match parse_rsa_public_key_pem(text) {
            Some(key) if encoding_type == "pkcs1" => key.to_pkcs1_pem(lf).ok(),
            Some(key) => rsa_public_key_to_pem(&key),
            None => Some(text.to_string()),
        };
    }
    if let Some(key) = parse_ec_signing_key_pem(text) {
        return match encoding_type {
            "sec1" => key.to_sec1_pem(),
            _ => key.to_private_key_pem(),
        };
    }
    match parse_rsa_private_key_pem(text) {
        Some(key) if encoding_type == "pkcs1" => {
            key.to_pkcs1_pem(lf).ok().map(|pem| pem.to_string())
        }
        Some(key) => key.to_pkcs8_pem(lf).ok().map(|pem| pem.to_string()),
        None => Some(text.to_string()),
    }
}

/// Why `{ key, format: "der", type }` names no key, worded as OpenSSL does.
enum DerError {
    Unreadable,
    MissingPassphrase,
    BadPassphrase,
}

pub(super) fn throw_unreadable_key() -> ! {
    DerError::Unreadable.throw()
}

impl DerError {
    fn throw(self) -> ! {
        match self {
            Self::Unreadable => throw_error_with_code(
                "error:1E08010C:DECODER routines::unsupported",
                "ERR_OSSL_UNSUPPORTED",
            ),
            Self::MissingPassphrase => perry_runtime::fs::validate::throw_type_error_with_code(
                "Passphrase required for encrypted key",
                "ERR_MISSING_PASSPHRASE",
            ),
            Self::BadPassphrase => throw_error_with_code(
                "error:1C800064:Provider routines::bad decrypt",
                "ERR_OSSL_BAD_DECRYPT",
            ),
        }
    }
}

/// The PEM of a `{ key, format: "der", type, encoding, passphrase }` input.
/// OpenSSL reads the structure the bytes hold, so `type` is checked and not
/// otherwise used. A public input takes a private key too.
pub(super) unsafe fn der_input_to_pem(input_bits: u64, public: bool) -> Zeroizing<String> {
    let scope = perry_runtime::gc::RuntimeHandleScope::new();
    let input = scope.root_nanbox_f64(f64::from_bits(input_bits));
    let field = |name: &[u8]| object_field_value(input.get_nanbox_f64().to_bits(), name);
    let der_type = field(b"type");
    match string_from_jsvalue(der_type.bits()).as_deref() {
        Some("pkcs1" | "pkcs8" | "sec1") => {}
        Some("spki") if public => {}
        _ => refuse("key.type", der_type),
    }
    let passphrase = object_field_bytes(input.get_nanbox_f64().to_bits(), b"passphrase");
    let passphrase = passphrase.map(Zeroizing::new);
    let encoding = f64::from_bits(field(b"encoding").bits());
    let tag = super::dh::encoding_name(encoding).unwrap_or(EncodingTag(0));
    let key = f64::from_bits(field(b"key").bits());
    let der = Zeroizing::new(super::dh::argument_bytes(key, tag));
    let pem = der_to_pem(&der, passphrase.as_deref().map(Vec::as_slice));
    drop((der, passphrase));
    pem.unwrap_or_else(|error| error.throw())
}

fn der_to_pem(der: &[u8], passphrase: Option<&[u8]>) -> Result<Zeroizing<String>, DerError> {
    let encode = |label: &'static str| {
        pkcs8::der::pem::encode_string(label, pkcs8::der::pem::LineEnding::LF, der)
            .map(Zeroizing::new)
            .map_err(|_| DerError::Unreadable)
    };
    if rsa::pkcs8::EncryptedPrivateKeyInfoRef::try_from(der).is_ok() {
        let passphrase = passphrase.ok_or(DerError::MissingPassphrase)?;
        return decrypt_private_pem(&encode(ENCRYPTED_PRIVATE_KEY_LABEL)?, passphrase)
            .map(Zeroizing::new)
            .ok_or(DerError::BadPassphrase);
    }
    let label = if rsa::pkcs8::PrivateKeyInfoRef::try_from(der).is_ok() {
        PRIVATE_KEY_LABEL
    } else if rsa::pkcs8::SubjectPublicKeyInfoRef::try_from(der).is_ok() {
        "PUBLIC KEY"
    } else if rsa::pkcs1::RsaPrivateKeyRef::try_from(der).is_ok() {
        "RSA PRIVATE KEY"
    } else if rsa::pkcs1::RsaPublicKeyRef::try_from(der).is_ok() {
        "RSA PUBLIC KEY"
    } else {
        "EC PRIVATE KEY"
    };
    encode(label)
}

fn incompatible(encoding: &str, key_type: &str) -> ! {
    throw_error_with_code(
        &format!("The selected key encoding {encoding} can only be used for {key_type} keys."),
        "ERR_CRYPTO_INCOMPATIBLE_KEY_OPTIONS",
    )
}

fn unsupported_format(format: &str) -> ! {
    throw_error_with_code(
        &format!("The key encoding format '{format}' is not supported"),
        "ERR_CRYPTO_UNSUPPORTED_OPERATION",
    )
}

/// Throws unless `format`, of a `{ key, format }` input, is one node reads.
pub(super) unsafe fn validate_input_format(input_bits: u64) {
    let format = object_field_value(input_bits, b"format");
    let name = string_from_jsvalue(format.bits());
    let known = ["pem", "der", "jwk"];
    if !format.is_undefined() && !name.is_some_and(|name| known.contains(&name.as_str())) {
        refuse("key.format", format);
    }
}

/// Throws for a `paramEncoding` node does not know. Perry writes named curves
/// for "explicit" too.
pub(super) unsafe fn validate_param_encoding(options_bits: u64) {
    let value = object_field_value(options_bits, b"paramEncoding");
    let name = string_from_jsvalue(value.bits());
    let known = value.is_undefined()
        || value.is_null()
        || matches!(name.as_deref(), Some("named" | "explicit"));
    if !known {
        refuse("options.paramEncoding", value);
    }
}
