//! Node's checks of the encoding options of `generateKeyPair`, in its order:
//! `publicKeyEncoding`, `privateKeyEncoding`, then the options of the key type.
use super::*;
use perry_runtime::fs::validate::throw_error_with_code;
use perry_runtime::validators::throw_invalid_arg_value;

fn refuse(name: &str, value: JSValue) -> ! {
    let received = unsafe { super::mac::inspected(f64::from_bits(value.bits())) };
    throw_invalid_arg_value(name, "is invalid", &received)
}

/// Throws for a `publicKeyEncoding` or `privateKeyEncoding` that names no
/// encoding of a `key_type` key ("rsa", "ec", ...). The encryption options are
/// `private_pem_for_encoding`'s to check.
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
        let field = |name: &[u8]| object_field_value(encoding.get_nanbox_f64().to_bits(), name);

        let format = field(b"format");
        let format_name = string_from_jsvalue(format.bits()).unwrap_or_default();
        match format_name.as_str() {
            "pem" | "der" | "jwk" => {}
            "raw-public" if public => unsupported_format(&format_name),
            "raw-private" | "raw-seed" if !public => unsupported_format(&format_name),
            _ => refuse(&format!("{encoding_name}.format"), format),
        }
        let encoding_type = field(b"type");
        let type_name = string_from_jsvalue(encoding_type.bits());
        match type_name.as_deref() {
            None if encoding_type.is_undefined() && format_name == "jwk" => {}
            Some("pkcs1") if key_type != "rsa" => incompatible("pkcs1", "RSA"),
            Some("sec1") if !public && key_type != "ec" => incompatible("sec1", "EC"),
            Some("pkcs1") => {}
            Some("spki") if public => {}
            Some("pkcs8" | "sec1") if !public => {}
            _ => refuse(&format!("{encoding_name}.type"), encoding_type),
        }
    }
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
