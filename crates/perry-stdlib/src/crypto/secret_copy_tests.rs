//! A failed call leaves no native copy of its secret behind. A JS throw skips
//! destructors, so a copy that is live when one passes is neither cleared nor
//! freed: each case repeats one failure with a large secret and bounds the
//! growth of the resident memory.
use super::pkcs12::js_crypto_parse_pkcs12;
use super::x509::string_value;
use super::*;
use perry_runtime::gc::{RuntimeHandle, RuntimeHandleScope};

pub(super) const SECRET_LEN: usize = 1 << 20;
const CALLS: usize = 96;
/// A quarter of what one leaked copy for each call adds up to.
const MAX_GROWTH: f64 = (SECRET_LEN * CALLS / 4) as f64;

fn undefined() -> f64 {
    f64::from_bits(JSValue::undefined().bits())
}

pub(super) fn bytes(bytes: &[u8]) -> f64 {
    perry_runtime::js_nanbox_pointer(unsafe { alloc_buffer_from_slice(bytes) } as i64)
}

fn resident_bytes() -> f64 {
    perry_runtime::gc::js_gc_collect();
    let usage = perry_runtime::process::js_process_memory_usage();
    let rss = unsafe { object_field_value(usage.to_bits(), b"rss") };
    f64::from_bits(rss.bits())
}

extern "C" fn refusing_getter(
    _closure: *const perry_runtime::closure::ClosureHeader,
    _this: perry_runtime::JsThis,
) -> f64 {
    perry_runtime::fs::validate::throw_error_with_code("refused", "ERR_GETTER")
}

/// An object of `members`, and of a member `getter` whose getter throws.
unsafe fn object(members: &[(&str, f64)], getter: Option<&str>) -> f64 {
    let scope = RuntimeHandleScope::new();
    let members: Vec<_> = members
        .iter()
        .map(|&(name, value)| (name, scope.root_nanbox_f64(value)))
        .collect();
    let object = scope.root_nanbox_f64(nanbox_pointer(js_object_alloc(0, 0)));
    let target = || perry_runtime::value::js_nanbox_get_pointer(object.get_nanbox_f64());
    for (name, value) in &members {
        let value = value.get_nanbox_f64();
        set_object_value_field(target() as *mut ObjectHeader, name.as_bytes(), value);
    }
    if let Some(name) = getter {
        let function = perry_runtime::closure::js_closure_alloc(
            perry_runtime::fn_info!(refusing_getter, 0),
            0,
        );
        let function = scope.root_nanbox_f64(perry_runtime::js_nanbox_pointer(function as i64));
        let name = string_value(name.as_bytes());
        perry_runtime::object::js_object_define_accessor(
            object.get_nanbox_f64(),
            name,
            function.get_nanbox_f64(),
            undefined(),
        );
    }
    object.get_nanbox_f64()
}

/// Repeats `call`, which must throw an error of `code`, with the rooted `args`.
pub(super) fn assert_no_copy_left<const N: usize>(
    code: Option<&str>,
    args: [f64; N],
    call: unsafe fn([f64; N]),
) {
    // The collector finds no handle before it is initialized.
    perry_runtime::gc::gc_init();
    let scope = RuntimeHandleScope::new();
    let args = args.map(|arg| scope.root_nanbox_f64(arg));
    let fail = || {
        let args = args.each_ref().map(RuntimeHandle::get_nanbox_f64);
        let error = perry_runtime::exception::catch_js_throw(|| unsafe { call(args) });
        let error = error.expect_err("the call throws");
        let thrown = unsafe { object_field_string(error.to_bits(), b"code") };
        assert_eq!(thrown.as_deref(), code);
    };
    for _ in 0..4 {
        fail();
    }
    let before = resident_bytes();
    for call in 0..CALLS {
        fail();
        if call % 8 == 0 {
            perry_runtime::gc::js_gc_collect();
        }
    }
    let growth = resident_bytes() - before;
    assert!(growth < MAX_GROWTH, "{code:?}: grew by {growth} bytes");
}

unsafe fn create_mac([algorithm, key, options]: [f64; 3]) {
    js_crypto_create_mac(algorithm, key, options);
}

#[test]
fn a_refused_create_mac_leaves_no_key() {
    let secret = [7; SECRET_LEN];
    unsafe {
        for (algorithm, getter, code) in [
            ("HMAC", None, "ERR_INVALID_ARG_VALUE"),
            ("nope", None, "ERR_CRYPTO_INVALID_MAC"),
            // Refused by OpenSSL, which reads the key first.
            ("Poly1305", None, "ERR_OSSL_INVALID_KEY_LENGTH"),
            ("HMAC", Some("digest"), "ERR_GETTER"),
        ] {
            let scope = RuntimeHandleScope::new();
            let algorithm = scope.root_nanbox_f64(string_value(algorithm.as_bytes()));
            let key = scope.root_nanbox_f64(bytes(&secret));
            let options = object(&[], getter);
            let args = [algorithm.get_nanbox_f64(), key.get_nanbox_f64(), options];
            assert_no_copy_left(Some(code), args, create_mac);
        }
    }
}

unsafe fn argon2_sync([parameters]: [f64; 1]) {
    let algorithm = perry_runtime::value::js_ffi_arg_ptr(string_value(b"argon2id"));
    js_crypto_argon2_sync(algorithm, parameters);
}

unsafe fn argon2_async([parameters]: [f64; 1]) {
    let algorithm = perry_runtime::value::js_ffi_arg_ptr(string_value(b"argon2id"));
    js_crypto_argon2_async(algorithm, parameters, undefined());
}

unsafe fn argon2_parameters(nonce: &[u8], associated_data: &[u8], getter: Option<&str>) -> f64 {
    let scope = RuntimeHandleScope::new();
    let secret = [7; SECRET_LEN];
    let [message, secret, nonce, associated_data] =
        [&secret[..], &secret, nonce, associated_data].map(|b| scope.root_nanbox_f64(bytes(b)));
    let mut members = vec![
        ("message", message.get_nanbox_f64()),
        ("secret", secret.get_nanbox_f64()),
        ("nonce", nonce.get_nanbox_f64()),
        ("associatedData", associated_data.get_nanbox_f64()),
        ("parallelism", 1.0),
        ("tagLength", 16.0),
        ("memory", 8.0),
        ("passes", 1.0),
    ];
    members.retain(|(name, _)| Some(*name) != getter);
    object(&members, getter)
}

#[test]
fn a_refused_argon2_leaves_no_message_or_secret() {
    let nonce = [1; 16];
    for call in [argon2_sync as unsafe fn([f64; 1]), argon2_async] {
        let refused = |nonce: &[u8], data: &[u8], getter, code| {
            let parameters = unsafe { argon2_parameters(nonce, data, getter) };
            assert_no_copy_left(Some(code), [parameters], call);
        };
        refused(&nonce[..7], &[], None, "ERR_OUT_OF_RANGE");
        // Refused by the Argon2 crate, which takes at most 32 bytes.
        refused(&nonce, &[1; 64], None, "ERR_OUT_OF_RANGE");
        refused(&nonce, &[], Some("associatedData"), "ERR_GETTER");
    }
}

unsafe fn scrypt_sync([password, options]: [f64; 2]) {
    js_crypto_scrypt_bytes(password, string_value(b"salt"), 32.0, options);
}

unsafe fn scrypt_async([password, options]: [f64; 2]) {
    js_crypto_scrypt_async(password, string_value(b"salt"), 32.0, options, undefined());
}

#[test]
fn a_refused_scrypt_leaves_no_password() {
    for call in [scrypt_sync as unsafe fn([f64; 2]), scrypt_async] {
        let refused = |members: &[(&str, f64)], getter, code| {
            let scope = RuntimeHandleScope::new();
            let password = scope.root_nanbox_f64(bytes(&[7; SECRET_LEN]));
            let options = unsafe { object(members, getter) };
            assert_no_copy_left(Some(code), [password.get_nanbox_f64(), options], call);
        };
        refused(&[("N", 3.0)], None, "ERR_CRYPTO_INVALID_SCRYPT_PARAMS");
        refused(&[], Some("maxmem"), "ERR_GETTER");
    }
}

unsafe fn pbkdf2_sync([password]: [f64; 1]) {
    let (salt, digest) = (string_value(b"salt"), string_value(b"nope"));
    js_crypto_pbkdf2_bytes(password, salt, 1.0, 32.0, digest);
}

unsafe fn pbkdf2_async([password]: [f64; 1]) {
    let (salt, digest) = (string_value(b"salt"), string_value(b"nope"));
    js_crypto_pbkdf2_async_alg(password, salt, 1.0, 32.0, digest, undefined());
}

#[test]
fn a_refused_pbkdf2_leaves_no_password() {
    for call in [pbkdf2_sync as unsafe fn([f64; 1]), pbkdf2_async] {
        let password = bytes(&[7; SECRET_LEN]);
        assert_no_copy_left(Some("ERR_CRYPTO_INVALID_DIGEST"), [password], call);
    }
}

unsafe fn timing_safe_equal([a, b]: [f64; 2]) {
    js_crypto_timing_safe_equal(a, b);
}

#[test]
fn a_refused_timing_safe_equal_leaves_no_input() {
    let scope = RuntimeHandleScope::new();
    let secret = scope.root_nanbox_f64(bytes(&[7; SECRET_LEN]));
    let other = bytes(&[7; 3]);
    let code = Some("ERR_CRYPTO_TIMING_SAFE_EQUAL_LENGTH");
    let args = [secret.get_nanbox_f64(), other];
    assert_no_copy_left(code, args, timing_safe_equal);
    let args = [secret.get_nanbox_f64(), 1.0];
    assert_no_copy_left(Some("ERR_INVALID_ARG_TYPE"), args, timing_safe_equal);
}

unsafe fn create_cipher([algorithm, key, iv, options]: [f64; 4]) {
    js_crypto_create_cipheriv(algorithm, key, iv, options);
}

unsafe fn create_decipher([algorithm, key, iv, options]: [f64; 4]) {
    js_crypto_create_decipheriv(algorithm, key, iv, options);
}

#[test]
fn a_refused_cipher_leaves_no_key() {
    for call in [create_cipher as unsafe fn([f64; 4]), create_decipher] {
        for (getter, code) in [
            (Some("authTagLength"), "ERR_GETTER"),
            (None, "ERR_CRYPTO_INVALID_KEYLEN"),
        ] {
            let scope = RuntimeHandleScope::new();
            let algorithm = scope.root_nanbox_f64(unsafe { string_value(b"aes-256-gcm") });
            let key = scope.root_nanbox_f64(bytes(&[7; SECRET_LEN]));
            let iv = scope.root_nanbox_f64(bytes(&[0; 12]));
            let options = unsafe { object(&[], getter) };
            let [algorithm, key, iv] = [algorithm, key, iv].map(|arg| arg.get_nanbox_f64());
            assert_no_copy_left(Some(code), [algorithm, key, iv, options], call);
        }
    }
}

unsafe fn parse_pkcs12([bundle, options]: [f64; 2]) {
    js_crypto_parse_pkcs12(bundle, options);
}

/// A bundle of a throwaway Ed25519 key, without a certificate.
#[cfg(not(target_os = "wasi"))]
fn key_bundle(passphrase: &std::ffi::CStr) -> Vec<u8> {
    use openssl_sys as ffi;
    use std::ptr::{null, null_mut};
    let seed: [u8; 32] = rand::random();
    unsafe {
        let id = ffi::EVP_PKEY_ED25519;
        let key = ffi::EVP_PKEY_new_raw_private_key(id, null_mut(), seed.as_ptr(), 32);
        let (cert, ca) = (null_mut(), null_mut());
        let pass = passphrase.as_ptr();
        let bundle = ffi::PKCS12_create(pass, null(), key, cert, ca, 0, 0, 1, 1, 0);
        let mut der = vec![0; ffi::i2d_PKCS12(bundle, null_mut()) as usize];
        ffi::i2d_PKCS12(bundle, &mut der.as_mut_ptr());
        ffi::PKCS12_free(bundle);
        ffi::EVP_PKEY_free(key);
        der
    }
}

#[test]
fn a_refused_pkcs12_leaves_no_passphrase() {
    let refused = |bundle: &[u8], passphrase: f64, code: &str| unsafe {
        let scope = RuntimeHandleScope::new();
        let options = scope.root_nanbox_f64(object(&[("passphrase", passphrase)], None));
        let args = [bytes(bundle), options.get_nanbox_f64()];
        assert_no_copy_left(Some(code), args, parse_pkcs12);
    };
    let secret = [b'x'; SECRET_LEN];
    refused(b"hello", bytes(&secret), "ERR_CRYPTO_OPERATION_FAILED");
    #[cfg(not(target_os = "wasi"))]
    refused(
        &key_bundle(c"right"),
        bytes(&secret),
        "ERR_OSSL_PKCS12_MAC_VERIFY_FAILURE",
    );
    refused(b"hello", bytes(&[0; SECRET_LEN]), "ERR_INVALID_ARG_VALUE");
}

/// The error text holds the start of the passphrase, as node's does, and no
/// native copy of the rest stays.
#[test]
fn a_passphrase_with_a_nul_is_cut_in_the_error() {
    let mut passphrase = vec![b'x'; SECRET_LEN];
    passphrase[0] = 0;
    unsafe {
        let options = object(&[("passphrase", string_value(&passphrase))], None);
        let args = [bytes(b"hello"), options];
        assert_no_copy_left(Some("ERR_INVALID_ARG_VALUE"), args, parse_pkcs12);
        let error = perry_runtime::exception::catch_js_throw(|| parse_pkcs12(args));
        let message = object_field_string(error.unwrap_err().to_bits(), b"message").unwrap();
        assert_eq!(message.len(), 203);
        assert!(message.ends_with("xxx..."));
    }
}

unsafe fn generate_ec([options]: [f64; 1]) {
    js_crypto_generate_key_pair_sync_ec_p256(options);
}

/// The passphrase of `privateKeyEncoding` outlives neither its own errors nor
/// those of the options read after it.
#[test]
fn a_refused_key_generation_leaves_no_passphrase() {
    for (format, cipher, getter, code) in [
        ("pem", "nope", None, "ERR_CRYPTO_UNKNOWN_CIPHER"),
        (
            "jwk",
            "aes-256-cbc",
            None,
            "ERR_CRYPTO_INCOMPATIBLE_KEY_OPTIONS",
        ),
        ("pem", "aes-256-cbc", None, "ERR_INVALID_ARG_TYPE"),
        ("pem", "aes-256-cbc", Some("namedCurve"), "ERR_GETTER"),
    ] {
        let scope = RuntimeHandleScope::new();
        let passphrase = scope.root_nanbox_f64(bytes(&[7; SECRET_LEN]));
        let [format, cipher, encoding] = [format, cipher, "pkcs8"]
            .map(|text| scope.root_nanbox_f64(unsafe { string_value(text.as_bytes()) }));
        let members = [
            ("format", format.get_nanbox_f64()),
            ("type", encoding.get_nanbox_f64()),
            ("cipher", cipher.get_nanbox_f64()),
            ("passphrase", passphrase.get_nanbox_f64()),
        ];
        let options = unsafe {
            let encoding = object(&members, None);
            object(&[("privateKeyEncoding", encoding)], getter)
        };
        assert_no_copy_left(Some(code), [options], generate_ec);
    }
}
