//! Node's `{ format, type, cipher, passphrase }` options: the encoding of a
//! generated or exported key, and the DER of an imported one.
use super::ec_sign::{is_ec_asym_type, parse_ec_public_key_pem, parse_ec_signing_key_pem};
use super::*;
use pkcs8::der::pem;

#[derive(Clone, Copy, PartialEq, Eq)]
enum KeyFormat {
    Pem,
    Der,
    Jwk,
}

/// A checked encoding. Encoding a key runs no program code. The passphrase is
/// copied then and not before: a later option can throw, which skips the
/// destructor of a copy.
pub(crate) struct KeyEncoding<'s> {
    format: KeyFormat,
    /// `spki`, `pkcs8`, `pkcs1` or `sec1`; empty for a JWK that names none.
    kind: &'static str,
    passphrase: Option<perry_runtime::gc::RuntimeHandle<'s>>,
}

fn throw_incompatible(encoding: &str, reason: &str) -> ! {
    perry_runtime::fs::validate::throw_error_with_code(
        &format!("The selected key encoding {encoding} {reason}."),
        "ERR_CRYPTO_INCOMPATIBLE_KEY_OPTIONS",
    )
}

pub(super) unsafe fn throw_invalid(name: &str, value: f64) -> ! {
    let received = super::mac::inspected(value);
    perry_runtime::validators::throw_invalid_arg_value(name, "is invalid", &received)
}

/// Node's `parseKeyEncoding` for a key being written. `name` is Node's spelling
/// of the options, `key_type` the `asymmetricKeyType`.
pub(crate) unsafe fn parse_key_encoding<'s>(
    scope: &'s perry_runtime::gc::RuntimeHandleScope,
    options: f64,
    name: &str,
    key_kind: KeyKind,
    key_type: &str,
) -> KeyEncoding<'s> {
    let options = scope.root_nanbox_f64(options);
    let read = |field: &[u8]| {
        let value = object_field_value(options.get_nanbox_f64().to_bits(), field);
        f64::from_bits(value.bits())
    };
    let format_value = read(b"format");
    let format = match string_from_jsvalue(format_value.to_bits()).as_deref() {
        Some("pem") => KeyFormat::Pem,
        Some("der") => KeyFormat::Der,
        Some("jwk") => KeyFormat::Jwk,
        _ => throw_invalid(&format!("{name}.format"), format_value),
    };
    let type_value = read(b"type");
    let type_name = string_from_jsvalue(type_value.to_bits());
    let kind = match (key_kind, type_name.as_deref()) {
        (_, Some("pkcs1")) => "pkcs1",
        (KeyKind::Public, Some("spki")) => "spki",
        (KeyKind::Private, Some("pkcs8")) => "pkcs8",
        (KeyKind::Private, Some("sec1")) => "sec1",
        _ if format == KeyFormat::Jwk && type_value.to_bits() == JSValue::undefined().bits() => "",
        _ => throw_invalid(&format!("{name}.type"), type_value),
    };
    if kind == "pkcs1" && key_type != "rsa" {
        throw_incompatible(kind, "can only be used for RSA keys");
    }
    if kind == "sec1" && key_type != "ec" {
        throw_incompatible(kind, "can only be used for EC keys");
    }
    let passphrase = match key_kind {
        KeyKind::Public => None,
        KeyKind::Private => {
            let der_only = format == KeyFormat::Der && matches!(kind, "pkcs1" | "sec1");
            encryption_passphrase(options.get_nanbox_f64().to_bits(), name, || {
                if der_only {
                    throw_incompatible(kind, "does not support encryption");
                }
            })
        }
    };
    KeyEncoding {
        format,
        kind,
        passphrase: passphrase.map(|value| scope.root_nanbox_f64(value)),
    }
}

/// `publicKeyEncoding` or `privateKeyEncoding` of `generateKeyPair`'s options,
/// `None` when the key is returned as a KeyObject.
pub(super) unsafe fn keygen_encoding<'s>(
    scope: &'s perry_runtime::gc::RuntimeHandleScope,
    options: f64,
    key_kind: KeyKind,
    key_type: &str,
) -> Option<KeyEncoding<'s>> {
    let field = match key_kind {
        KeyKind::Public => "publicKeyEncoding",
        KeyKind::Private => "privateKeyEncoding",
    };
    let name = format!("options.{field}");
    let value = object_field_value(options.to_bits(), field.as_bytes());
    if value.is_undefined() || value.is_null() {
        return None;
    }
    let value = f64::from_bits(value.bits());
    if !value_is_object(value) {
        throw_invalid(&name, value);
    }
    let encoding = parse_key_encoding(scope, value, &name, key_kind, key_type);
    // Node returns such a JWK in the clear; this refuses the request.
    if encoding.format == KeyFormat::Jwk && encoding.passphrase.is_some() {
        throw_jwk_encryption();
    }
    Some(encoding)
}

unsafe fn throw_not_encodable() -> ! {
    perry_runtime::fs::validate::throw_error_with_code(
        "The key cannot be encoded",
        "ERR_CRYPTO_UNSUPPORTED_OPERATION",
    )
}

/// `typeof value === "object"`, for a value that is not `null`.
unsafe fn value_is_object(value: f64) -> bool {
    JSValue::from_bits(value.to_bits()).is_pointer()
        && !js_is_function(value)
        && perry_runtime::symbol::js_is_symbol(value) == 0
}

impl KeyEncoding<'_> {
    /// The key a KeyObject holds as `text`, in this encoding. The error is what
    /// throws, for the caller to call once `text` is gone.
    pub(crate) unsafe fn encode(
        &self,
        text: &str,
        key_kind: KeyKind,
        asym_type: u8,
    ) -> Result<f64, unsafe fn() -> !> {
        if self.format == KeyFormat::Jwk {
            return crate::webcrypto::key_object_jwk(text, key_kind, asym_type);
        }
        let passphrase = self
            .passphrase
            .as_ref()
            .map(|value| Zeroizing::new(argument_bytes(value.get_nanbox_f64())));
        // shortcut: an encrypted `pkcs1` / `sec1` PEM is written as encrypted
        // PKCS#8, not as OpenSSL's `DEK-Info` PEM; needs that KDF to change.
        let kind = match &passphrase {
            Some(_) => "pkcs8",
            None => self.kind,
        };
        let pem = key_pem(text, key_kind, asym_type, kind)
            .map(Zeroizing::new)
            .and_then(|pem| match &passphrase {
                Some(passphrase) => encrypt_private_pem(&pem, passphrase).map(Zeroizing::new),
                None => Some(pem),
            });
        let Some(pem) = pem else {
            return Err(throw_not_encodable);
        };
        if self.format == KeyFormat::Pem {
            return Ok(string_value(pem.as_bytes()));
        }
        let der = pem::decode_vec(pem.as_bytes()).map(|(_, der)| der);
        Ok(nanbox_ptr(alloc_buffer_from_slice(&Zeroizing::new(
            der.unwrap_or_default(),
        ))))
    }
}

/// The PEM of a KeyObject's key in `encoding`, whatever encoding it was
/// imported from.
pub(super) fn key_pem(
    text: &str,
    key_kind: KeyKind,
    asym_type: u8,
    encoding: &str,
) -> Option<String> {
    use rsa::pkcs1::{EncodeRsaPrivateKey as _, EncodeRsaPublicKey as _};
    use rsa::pkcs8::{EncodePrivateKey as _, EncodePublicKey as _};
    let lf = pem::LineEnding::LF;
    let ec = is_ec_asym_type(asym_type);
    Some(match (key_kind, encoding) {
        (KeyKind::Private, "pkcs1") => {
            let key = parse_rsa_private_key_pem(text)?;
            key.to_pkcs1_pem(lf).ok()?.to_string()
        }
        (KeyKind::Public, "pkcs1") => parse_rsa_public_key_pem(text)?.to_pkcs1_pem(lf).ok()?,
        (KeyKind::Private, "sec1") => parse_ec_signing_key_pem(text)?.to_sec1_pem()?,
        (KeyKind::Private, _) if asym_type == 1 => {
            let key = parse_rsa_private_key_pem(text)?;
            key.to_pkcs8_pem(lf).ok()?.to_string()
        }
        (KeyKind::Public, _) if asym_type == 1 => {
            let key = parse_rsa_public_key_pem(text)?;
            key.to_public_key_pem(lf).ok()?
        }
        (KeyKind::Private, _) if ec => parse_ec_signing_key_pem(text)?.to_private_key_pem()?,
        (KeyKind::Public, _) if ec => parse_ec_public_key_pem(text)?.to_public_key_pem()?,
        _ => curve25519_pem_from_surrogate(text).unwrap_or_else(|| text.to_string()),
    })
}

/// The PEM labels to try for a `format: "der"` key of the given `type`.
/// `private` is whether a private key is asked for. An unknown type throws.
pub(super) unsafe fn der_labels(
    type_value: f64,
    private: bool,
    arg: KeyArg,
) -> &'static [&'static str] {
    match string_from_jsvalue(type_value.to_bits()).as_deref() {
        Some("pkcs8") => &[PRIVATE_KEY_LABEL],
        Some("spki") if !private => &["PUBLIC KEY"],
        Some("pkcs1") if !private => &["RSA PUBLIC KEY", "RSA PRIVATE KEY"],
        // OpenSSL reads either traditional form under either name.
        Some("pkcs1" | "sec1") => &["RSA PRIVATE KEY", "EC PRIVATE KEY", PRIVATE_KEY_LABEL],
        _ => throw_invalid(&format!("{}.type", arg.name), type_value),
    }
}

/// The key in `der` as PEM text or a surrogate. Bytes that are no key of the
/// [`der_labels`] throw.
pub(super) unsafe fn der_input_pem(
    der: Zeroizing<Vec<u8>>,
    labels: &[&str],
    passphrase: Option<Zeroizing<Vec<u8>>>,
) -> Option<Zeroizing<String>> {
    let encrypted = labels[0] == PRIVATE_KEY_LABEL
        && rsa::pkcs8::EncryptedPrivateKeyInfoRef::try_from(der.as_slice()).is_ok();
    let pem = if encrypted {
        let Some(passphrase) = passphrase else {
            drop(der);
            perry_runtime::fs::validate::throw_type_error_with_code(
                "Passphrase required for encrypted key",
                "ERR_MISSING_PASSPHRASE",
            )
        };
        decrypt_private_der(&der, &passphrase).map(Zeroizing::new)
    } else {
        drop(passphrase);
        labels.iter().find_map(|label| {
            let pem = pem::encode_string(label, pem::LineEnding::LF, &der).ok()?;
            let pem = private_pem_or_surrogate(Zeroizing::new(pem));
            let known = if label.ends_with("PRIVATE KEY") {
                classify_private_key_surrogate(&pem)
            } else {
                classify_public_key_surrogate(&pem)
            };
            known.map(|_| pem)
        })
    };
    drop(der);
    if pem.is_none() {
        throw_key_refusal(if encrypted {
            BAD_DECRYPT
        } else {
            UNSUPPORTED_KEY
        });
    }
    pem.map(private_pem_or_surrogate)
}
