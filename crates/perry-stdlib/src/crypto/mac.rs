//! `crypto.createMac(algorithm, key[, options])` and `crypto.getMacs()`: the
//! MAC implementations OpenSSL's providers fetch (`EVP_MAC`), configured
//! through node's option names. The `Mac` object itself is a digest family in
//! `hash_handles.rs`; this module owns its OpenSSL context.

use super::*;

/// A node option and the provider parameter it sets.
struct MacOption {
    node: &'static str,
    param: &'static [u8],
    kind: OptionKind,
}

#[derive(Clone, Copy, PartialEq)]
enum OptionKind {
    Utf8,
    Octets,
    Size,
}

static MAC_OPTIONS: [MacOption; 6] = [
    MacOption {
        node: "digest",
        param: b"digest\0",
        kind: OptionKind::Utf8,
    },
    MacOption {
        node: "cipher",
        param: b"cipher\0",
        kind: OptionKind::Utf8,
    },
    MacOption {
        node: "iv",
        param: b"iv\0",
        kind: OptionKind::Octets,
    },
    MacOption {
        node: "customization",
        param: b"custom\0",
        kind: OptionKind::Octets,
    },
    MacOption {
        node: "salt",
        param: b"salt\0",
        kind: OptionKind::Octets,
    },
    MacOption {
        node: "outputLength",
        param: b"size\0",
        kind: OptionKind::Size,
    },
];

enum OptionValue {
    Text(std::ffi::CString),
    Bytes(Vec<u8>),
    Size(usize),
}

const BUFFER_SOURCE: &str = "an instance of ArrayBuffer, Buffer, TypedArray, or DataView";

/// `util.inspect(value)`, for the `Received ...` of an `ERR_INVALID_ARG_VALUE`.
pub(super) unsafe fn inspected(value: f64) -> String {
    if let Some(text) = perry_runtime::string::key_object_inspected(value) {
        return text.to_string();
    }
    let undefined = f64::from_bits(JSValue::undefined().bits());
    string_from_jsvalue(perry_runtime::builtins::js_util_inspect(value, undefined).to_bits())
        .unwrap_or_default()
}

/// `new KeyObject(type, handle)`: a program holds no native key handle, so node
/// rejects one argument or the other.
pub(super) unsafe fn throw_key_object_construct(kind: f64, handle: f64) -> ! {
    let name = string_from_jsvalue(kind.to_bits());
    if !matches!(name.as_deref(), Some("secret" | "public" | "private")) {
        perry_runtime::validators::throw_invalid_arg_value("type", "is invalid", &inspected(kind));
    }
    perry_runtime::validators::throw_invalid_arg_type("handle", "of type object", handle)
}

/// A `Mac`'s `inputEncoding` / `outputEncoding` argument, checked before the
/// context changes: `None` when it is absent (or, for output, `'buffer'`).
pub(super) unsafe fn mac_encoding(value: f64, name: &str, output: bool) -> Option<EncodingTag> {
    if JSValue::from_bits(value.to_bits()).is_undefined() {
        return None;
    }
    perry_runtime::validators::validate_string(value, name);
    let text = string_from_jsvalue(value.to_bits())
        .unwrap_or_default()
        .to_ascii_lowercase();
    if output && text == "buffer" {
        return None;
    }
    match encoding_tag_from_name(&text) {
        Some(tag) => Some(tag),
        None => perry_runtime::validators::throw_invalid_arg_value(
            name,
            "is invalid",
            &inspected(value),
        ),
    }
}

/// node's check of a provider name: a string, non-empty, no NUL byte.
unsafe fn validate_provider_name(value: f64, name: &str) {
    perry_runtime::validators::validate_string(value, name);
    let valid = string_from_jsvalue(value.to_bits())
        .is_some_and(|text| !text.is_empty() && !text.contains('\0'));
    if !valid {
        perry_runtime::validators::throw_invalid_arg_value(
            name,
            "must be non-empty and contain no NUL bytes",
            &inspected(value),
        );
    }
}

/// Whether [`buffer_source_bytes`] reads `value`.
pub(super) unsafe fn is_buffer_source(value: f64) -> bool {
    !JSValue::from_bits(value.to_bits()).is_any_string() && is_byte_source(value)
}

/// The bytes of an `ArrayBuffer`, `Buffer`, `TypedArray` or `DataView`
/// (a secret `KeyObject` is a branded Buffer); `None` for anything else.
pub(super) unsafe fn buffer_source_bytes(value: f64) -> Option<Vec<u8>> {
    let js = JSValue::from_bits(value.to_bits());
    if js.is_any_string() || !js.is_pointer() {
        return None;
    }
    perry_runtime::buffer::bytes::no_gc(|scope| {
        perry_runtime::buffer::bytes::bytes(value, scope)
            .ok()
            .map(<[u8]>::to_vec)
    })
}

/// What `createMac` copies out of its arguments.
struct MacInputs {
    name: String,
    key: Zeroizing<Vec<u8>>,
    given: Vec<(&'static MacOption, OptionValue)>,
}

/// node's JS-side validation, in its order: `algorithm`, `options`, each MAC
/// option's type, then `key`. A throw skips destructors and an option getter
/// can change the key, so nothing is copied until everything is checked.
unsafe fn validated_arguments(algorithm: f64, key: f64, options: f64) -> MacInputs {
    let scope = perry_runtime::gc::RuntimeHandleScope::new();
    let algorithm = scope.root_nanbox_f64(algorithm);
    let key = scope.root_nanbox_f64(key);
    let options = scope.root_nanbox_f64(options);
    validate_provider_name(algorithm.get_nanbox_f64(), "algorithm");
    let is_undefined = |value: f64| JSValue::from_bits(value.to_bits()).is_undefined();
    let has_options = !is_undefined(options.get_nanbox_f64());
    if has_options {
        perry_runtime::validators::validate_object(options.get_nanbox_f64(), "options");
    }
    let fields = MAC_OPTIONS.each_ref().map(|option| {
        let value = if has_options {
            object_field_value(options.get_nanbox_u64(), option.node.as_bytes())
        } else {
            JSValue::undefined()
        };
        let field = scope.root_nanbox_f64(f64::from_bits(value.bits()));
        if !value.is_undefined() {
            validate_option(option, field.get_nanbox_f64());
        }
        field
    });
    let key = key.get_nanbox_f64();
    if !is_buffer_source(key) {
        throw_invalid_mac_key(key);
    }
    let copied = |option: &MacOption, field: f64| match option.kind {
        OptionKind::Utf8 => {
            let text = string_from_jsvalue(field.to_bits()).unwrap_or_default();
            OptionValue::Text(std::ffi::CString::new(text).unwrap_or_default())
        }
        OptionKind::Octets => OptionValue::Bytes(buffer_source_bytes(field).unwrap_or_default()),
        OptionKind::Size => {
            OptionValue::Size(JSValue::from_bits(field.to_bits()).to_number() as usize)
        }
    };
    MacInputs {
        name: string_from_jsvalue(algorithm.get_nanbox_u64()).unwrap_or_default(),
        key: Zeroizing::new(buffer_source_bytes(key).unwrap_or_default()),
        given: MAC_OPTIONS
            .iter()
            .zip(&fields)
            .filter(|(_, field)| !is_undefined(field.get_nanbox_f64()))
            .map(|(option, field)| (option, copied(option, field.get_nanbox_f64())))
            .collect(),
    }
}

unsafe fn validate_option(option: &MacOption, field: f64) {
    let property = format!("options.{}", option.node);
    match option.kind {
        OptionKind::Utf8 => validate_provider_name(field, &property),
        OptionKind::Octets if !is_buffer_source(field) => {
            perry_runtime::validators::throw_invalid_arg_type(&property, BUFFER_SOURCE, field)
        }
        OptionKind::Octets => {}
        OptionKind::Size => {
            perry_runtime::validators::validate_uint32(field, &property);
        }
    }
}

const MAC_KEY: &str = "an instance of ArrayBuffer, Buffer, TypedArray, DataView, or KeyObject";

/// An asymmetric `KeyObject` is a branded string holding its key material, so
/// it is named by its class, as node does, and never echoed.
unsafe fn throw_invalid_mac_key(key: f64) -> ! {
    match perry_runtime::string::asymmetric_key_meta(key).map(|(kind, _)| kind) {
        Some(kind) => perry_runtime::fs::validate::throw_type_error_with_code(
            &format!(
                "The \"key\" argument must be {MAC_KEY}. Received an instance of {}",
                if kind == 2 {
                    "PrivateKeyObject"
                } else {
                    "PublicKeyObject"
                }
            ),
            "ERR_INVALID_ARG_TYPE",
        ),
        None => perry_runtime::validators::throw_invalid_arg_type("key", MAC_KEY, key),
    }
}

/// Why no context was made. Returned, so that no key bytes are live when it is
/// thrown.
enum MacError {
    /// No provider has a MAC of this name.
    Unknown(String),
    /// The rejected option and the reason.
    #[cfg(not(target_os = "wasi"))]
    Option(&'static str, String),
    /// OpenSSL's queued error.
    #[cfg(not(target_os = "wasi"))]
    Init,
}

impl MacError {
    fn throw(self) -> ! {
        use perry_runtime::fs::validate::throw_type_error_with_code;
        match self {
            Self::Unknown(name) => throw_type_error_with_code(
                &format!("Invalid MAC: {name}"),
                "ERR_CRYPTO_INVALID_MAC",
            ),
            #[cfg(not(target_os = "wasi"))]
            Self::Option(option, reason) => throw_type_error_with_code(
                &format!("The property 'options.{option}' {reason}"),
                "ERR_INVALID_ARG_VALUE",
            ),
            #[cfg(not(target_os = "wasi"))]
            Self::Init => {
                throw_openssl_error(("ERR_CRYPTO_OPERATION_FAILED", "Failed to initialize MAC"))
            }
        }
    }
}

#[cfg(not(target_os = "wasi"))]
pub(super) use openssl_backend::{mac_names, MacContext};

#[cfg(not(target_os = "wasi"))]
mod openssl_backend {
    use super::*;
    use openssl_sys as ffi;
    use std::ffi::{c_char, c_int, c_ulong, c_void, CStr};

    unsafe extern "C" {
        fn ERR_error_string_n(e: c_ulong, buf: *mut c_char, len: usize);
        fn OSSL_PARAM_construct_utf8_string(
            key: *const c_char,
            buf: *mut c_char,
            bsize: usize,
        ) -> ffi::OSSL_PARAM;
        fn OSSL_PARAM_construct_size_t(key: *const c_char, buf: *mut usize) -> ffi::OSSL_PARAM;
        fn EVP_MAC_do_all_provided(
            libctx: *mut ffi::OSSL_LIB_CTX,
            f: unsafe extern "C" fn(*mut ffi::EVP_MAC, *mut c_void),
            arg: *mut c_void,
        );
        fn EVP_MAC_names_do_all(
            mac: *const ffi::EVP_MAC,
            f: unsafe extern "C" fn(*const c_char, *mut c_void),
            data: *mut c_void,
        ) -> c_int;
    }

    /// node's code for an OpenSSL error: `ERR_OSSL_<LIB>_<REASON>` for the
    /// libraries node's `OSSL_ERROR_CODES_MAP` names (numbers from OpenSSL's
    /// `err.h`), `ERR_OSSL_<REASON>` for any other (the provider library among
    /// them), and `ERR_SSL_<REASON>` for the SSL library, which node never
    /// gives an `OSSL_` prefix.
    fn openssl_error_code(lib: c_int, reason: &str) -> String {
        let lib = match lib {
            2 => "SYS_",
            3 => "BN_",
            4 => "RSA_",
            5 => "DH_",
            6 => "EVP_",
            7 => "BUF_",
            8 => "OBJ_",
            9 => "PEM_",
            10 => "DSA_",
            11 => "X509_",
            13 => "ASN1_",
            14 => "CONF_",
            15 => "CRYPTO_",
            16 => "EC_",
            20 => return format!("ERR_SSL_{reason}"),
            32 => "BIO_",
            33 => "PKCS7_",
            34 => "X509V3_",
            35 => "PKCS12_",
            36 => "RAND_",
            37 => "DSO_",
            38 => "ENGINE_",
            39 => "OCSP_",
            40 => "UI_",
            41 => "COMP_",
            42 => "ECDSA_",
            43 => "ECDH_",
            44 => "OSSL_STORE_",
            45 => "FIPS_",
            46 => "CMS_",
            47 => "TS_",
            48 => "HMAC_",
            50 => "CT_",
            51 => "ASYNC_",
            52 => "KDF_",
            53 => "SM2_",
            128 => "USER_",
            _ => "",
        };
        format!("ERR_OSSL_{lib}{reason}")
    }

    /// Throw the oldest queued OpenSSL error as node does: an `Error` with
    /// OpenSSL's `error:...` text and an own `code` `ERR_OSSL_<LIB>_<REASON>`,
    /// the queue cleared. `fallback` is the `(code, message)` thrown when the
    /// queue is empty.
    pub(in crate::crypto) fn throw_openssl_error(fallback: (&'static str, &str)) -> ! {
        let error = unsafe { ffi::ERR_get_error() };
        unsafe { ffi::ERR_clear_error() };
        if error == 0 {
            perry_runtime::fs::validate::throw_error_with_code(fallback.1, fallback.0);
        }
        let mut text = [0 as c_char; 256];
        unsafe { ERR_error_string_n(error, text.as_mut_ptr(), text.len()) };
        let message = unsafe { CStr::from_ptr(text.as_ptr()) }
            .to_string_lossy()
            .into_owned();
        let reason = unsafe { ffi::ERR_reason_error_string(error) };
        let reason = if reason.is_null() {
            String::new()
        } else {
            unsafe { CStr::from_ptr(reason) }
                .to_string_lossy()
                .to_ascii_uppercase()
                .replace(' ', "_")
        };
        let code = openssl_error_code(ffi::ERR_GET_LIB(error as _), &reason);
        let scope = perry_runtime::gc::RuntimeHandleScope::new();
        let msg = js_string_from_bytes(message.as_ptr(), message.len() as u32);
        let err = perry_runtime::error::CoreError::error(msg).root(&scope);
        unsafe {
            set_object_string_field(
                perry_runtime::value::js_nanbox_get_pointer(err.value()) as *mut ObjectHeader,
                b"code",
                &code,
            )
        };
        perry_runtime::exception::throw_core(err.error())
    }

    /// #15739: every library node's `OSSL_ERROR_CODES_MAP` names gets its
    /// prefix; SSL and unmapped libraries follow node's two exceptions.
    #[cfg(test)]
    #[test]
    fn openssl_error_codes_follow_node_map() {
        for (lib, code) in [
            (6, "ERR_OSSL_EVP_X"),
            (37, "ERR_OSSL_DSO_X"),
            (38, "ERR_OSSL_ENGINE_X"),
            (39, "ERR_OSSL_OCSP_X"),
            (40, "ERR_OSSL_UI_X"),
            (41, "ERR_OSSL_COMP_X"),
            (42, "ERR_OSSL_ECDSA_X"),
            (43, "ERR_OSSL_ECDH_X"),
            (44, "ERR_OSSL_OSSL_STORE_X"),
            (45, "ERR_OSSL_FIPS_X"),
            (47, "ERR_OSSL_TS_X"),
            (50, "ERR_OSSL_CT_X"),
            (51, "ERR_OSSL_ASYNC_X"),
            (53, "ERR_OSSL_SM2_X"),
            (128, "ERR_OSSL_USER_X"),
            (20, "ERR_SSL_X"),
            (57, "ERR_OSSL_X"),
        ] {
            assert_eq!(openssl_error_code(lib, "X"), code, "library {lib}");
        }
    }

    /// An initialized `EVP_MAC_CTX`, freed on drop.
    pub(in crate::crypto) struct MacContext(*mut ffi::EVP_MAC_CTX);

    impl Drop for MacContext {
        fn drop(&mut self) {
            unsafe { ffi::EVP_MAC_CTX_free(self.0) };
        }
    }

    impl MacContext {
        /// `createMac(algorithm, key, options)`: validate as node does, fetch
        /// the implementation and initialize it with the key and options.
        pub(in crate::crypto) unsafe fn create(algorithm: f64, key: f64, options: f64) -> Self {
            Self::open(validated_arguments(algorithm, key, options))
                .unwrap_or_else(|error| error.throw())
        }

        unsafe fn open(inputs: MacInputs) -> Result<Self, MacError> {
            let name = std::ffi::CString::new(inputs.name.as_str()).unwrap_or_default();
            let mac = ffi::EVP_MAC_fetch(std::ptr::null_mut(), name.as_ptr(), std::ptr::null());
            if mac.is_null() {
                ffi::ERR_clear_error();
                return Err(MacError::Unknown(inputs.name));
            }
            let context = Self::configure(mac, &inputs.name, &inputs.key, inputs.given);
            ffi::EVP_MAC_free(mac);
            context
        }

        unsafe fn configure(
            mac: *mut ffi::EVP_MAC,
            name: &str,
            key: &[u8],
            mut given: Vec<(&'static MacOption, OptionValue)>,
        ) -> Result<Self, MacError> {
            let settable = ffi::EVP_MAC_settable_ctx_params(mac);
            for (option, _) in &given {
                if ffi::OSSL_PARAM_locate_const(settable, option.param.as_ptr().cast()).is_null() {
                    let reason = format!("is not supported by MAC {name}");
                    return Err(MacError::Option(option.node, reason));
                }
            }
            let has = |node: &str| given.iter().any(|(option, _)| option.node == node);
            let is_a = |family: &[u8]| ffi::EVP_MAC_is_a(mac, family.as_ptr().cast()) == 1;
            let required = if is_a(b"HMAC\0") && !has("digest") {
                Some("digest")
            } else if (is_a(b"CMAC\0") || is_a(b"GMAC\0")) && !has("cipher") {
                Some("cipher")
            } else {
                None
            };
            if let Some(option) = required {
                return Err(MacError::Option(option, format!("is required for {name}")));
            }
            let empty_iv = given.iter().any(|(option, value)| {
                option.node == "iv" && matches!(value, OptionValue::Bytes(b) if b.is_empty())
            });
            if is_a(b"GMAC\0") && (!has("iv") || empty_iv) {
                let reason = format!("must be non-empty for {name}");
                return Err(MacError::Option("iv", reason));
            }
            let output_length = given.iter().find_map(|(option, value)| match value {
                OptionValue::Size(size) if option.kind == OptionKind::Size => Some(*size),
                _ => None,
            });
            let mut params: Vec<ffi::OSSL_PARAM> = given
                .iter_mut()
                .map(|(option, value)| {
                    let key = option.param.as_ptr().cast::<c_char>();
                    match value {
                        OptionValue::Text(text) => {
                            OSSL_PARAM_construct_utf8_string(key, text.as_ptr().cast_mut(), 0)
                        }
                        OptionValue::Bytes(bytes) => ffi::OSSL_PARAM_construct_octet_string(
                            key,
                            bytes.as_mut_ptr().cast(),
                            bytes.len(),
                        ),
                        OptionValue::Size(size) => OSSL_PARAM_construct_size_t(key, size),
                    }
                })
                .collect();
            params.push(ffi::OSSL_PARAM_construct_end());
            let context = Self(ffi::EVP_MAC_CTX_new(mac));
            if context.0.is_null()
                || ffi::EVP_MAC_init(context.0, key.as_ptr(), key.len(), params.as_ptr()) != 1
            {
                return Err(MacError::Init);
            }
            let size = ffi::EVP_MAC_CTX_get_mac_size(context.0);
            if output_length.is_some_and(|wanted| wanted != size)
                || (output_length.is_none() && size == 0)
            {
                let reason = format!("was not honored by MAC {name}");
                return Err(MacError::Option("outputLength", reason));
            }
            Ok(context)
        }

        /// False when the provider rejected the data; its error stays queued
        /// for the caller to throw once no payload is borrowed.
        pub(in crate::crypto) fn update(&mut self, bytes: &[u8]) -> bool {
            unsafe { ffi::EVP_MAC_update(self.0, bytes.as_ptr(), bytes.len()) == 1 }
        }

        pub(in crate::crypto) fn finish(self) -> Vec<u8> {
            let size = unsafe { ffi::EVP_MAC_CTX_get_mac_size(self.0) };
            let mut out = vec![0u8; size];
            let mut written = 0usize;
            if unsafe { ffi::EVP_MAC_final(self.0, out.as_mut_ptr(), &mut written, size) } != 1 {
                drop((self, out));
                throw_openssl_error(("ERR_CRYPTO_OPERATION_FAILED", "MAC finalization failed"));
            }
            out.truncate(written);
            out
        }
    }

    unsafe extern "C" fn collect_name(name: *const c_char, names: *mut c_void) {
        let names = &mut *names.cast::<Vec<String>>();
        let name = CStr::from_ptr(name).to_string_lossy().to_ascii_lowercase();
        if !name.starts_with(|c: char| c.is_ascii_digit()) {
            names.push(name);
        }
    }

    unsafe extern "C" fn collect_mac(mac: *mut ffi::EVP_MAC, names: *mut c_void) {
        EVP_MAC_names_do_all(mac, collect_name, names);
    }

    /// The sorted, lowercase names and aliases of every fetchable MAC,
    /// numeric OID aliases left out.
    pub(in crate::crypto) fn mac_names() -> Vec<String> {
        let mut names: Vec<String> = Vec::new();
        unsafe {
            EVP_MAC_do_all_provided(
                std::ptr::null_mut(),
                collect_mac,
                (&mut names as *mut Vec<String>).cast(),
            )
        };
        names.sort();
        names.dedup();
        names
    }
}

/// Without OpenSSL (WASI) no MAC is fetchable: `getMacs()` is empty and
/// `createMac` rejects every algorithm after node's argument validation.
#[cfg(target_os = "wasi")]
pub(super) struct MacContext;

#[cfg(target_os = "wasi")]
impl MacContext {
    pub(super) unsafe fn create(algorithm: f64, key: f64, options: f64) -> Self {
        let MacInputs { name, key, given } = validated_arguments(algorithm, key, options);
        drop((key, given));
        MacError::Unknown(name).throw()
    }

    pub(super) fn update(&mut self, _bytes: &[u8]) -> bool {
        true
    }

    pub(super) fn finish(self) -> Vec<u8> {
        Vec::new()
    }
}

#[cfg(target_os = "wasi")]
pub(super) fn mac_names() -> Vec<String> {
    Vec::new()
}

#[cfg(not(target_os = "wasi"))]
pub(super) use openssl_backend::throw_openssl_error;

#[cfg(target_os = "wasi")]
pub(super) fn throw_openssl_error(fallback: (&'static str, &str)) -> ! {
    perry_runtime::fs::validate::throw_error_with_code(fallback.1, fallback.0)
}

/// `crypto.getMacs()`: a fresh array on every call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn js_crypto_get_macs() -> *mut perry_runtime::array::ArrayHeader {
    let names = mac_names();
    string_array(&names.iter().map(String::as_str).collect::<Vec<_>>())
}

#[cfg(test)]
mod zeroize_tests {
    use super::*;

    /// #15740: the MAC key bytes clear on drop.
    #[test]
    fn mac_key_bytes_are_cleared_on_drop() {
        let _: fn(&MacInputs) -> &Zeroizing<Vec<u8>> = |inputs| &inputs.key;
    }
}
