//! PKCS#8 and SPKI of the key pairs a CryptoKey holds as bare bytes: the scalar
//! or the point of an EC key, and the raw key of Ed25519, Ed448, X25519 and X448.
use super::*;
use crate::crypto::unsupported_key::{
    EcKey, INTEGER, OCTET_STRING, OID, SEQUENCE, ec_key, encode, next, only, pkcs8, take,
};
use zeroize::Zeroizing;

const BIT_STRING: u8 = 0x03;
/// `[1]`, the public key in an `ECPrivateKey`.
const EC_PUBLIC: u8 = 0xa1;

const INVALID: &str = "Invalid keyData";

/// The encoded algorithm and curve; a key that is no EC key has no curve.
fn identifier(algo: KeyAlgo) -> Option<(&'static [u8], &'static [u8])> {
    let curve: &[u8] = match ec_curve_for_key_algo(algo) {
        Some(EcNamedCurve::P256) => b"\x06\x08\x2a\x86\x48\xce\x3d\x03\x01\x07",
        Some(EcNamedCurve::P384) => b"\x06\x05\x2b\x81\x04\x00\x22",
        Some(EcNamedCurve::P521) => b"\x06\x05\x2b\x81\x04\x00\x23",
        None => b"",
    };
    let algorithm: &[u8] = match algo {
        KeyAlgo::X25519 => b"\x06\x03\x2b\x65\x6e",
        KeyAlgo::X448 => b"\x06\x03\x2b\x65\x6f",
        KeyAlgo::Ed25519 => b"\x06\x03\x2b\x65\x70",
        KeyAlgo::Ed448 => b"\x06\x03\x2b\x65\x71",
        _ if curve.is_empty() => return None,
        _ => b"\x06\x07\x2a\x86\x48\xce\x3d\x02\x01",
    };
    Some((algorithm, curve))
}

/// Whether a CryptoKey of `algo` holds bare bytes, which this module encodes.
pub(super) fn is_bare_key_algo(algo: KeyAlgo) -> bool {
    identifier(algo).is_some()
}

/// The uncompressed form of the SEC1 point `point`, when it is on `curve`.
fn uncompressed_point(curve: EcNamedCurve, point: &[u8]) -> Option<Vec<u8>> {
    let point = match curve {
        EcNamedCurve::P256 => P256PublicKey::from_sec1_bytes(point)
            .ok()?
            .to_sec1_point(false)
            .as_bytes()
            .to_vec(),
        EcNamedCurve::P384 => P384PublicKey::from_sec1_bytes(point)
            .ok()?
            .to_sec1_point(false)
            .as_bytes()
            .to_vec(),
        EcNamedCurve::P521 => P521PublicKey::from_sec1_bytes(point)
            .ok()?
            .to_sec1_point(false)
            .as_bytes()
            .to_vec(),
    };
    Some(point)
}

/// The PKCS#8 of a private key, the SPKI of a public one.
pub(super) fn bare_key_to_der(
    algo: KeyAlgo,
    kind: KeyKind,
    key: &[u8],
) -> Option<Zeroizing<Vec<u8>>> {
    let (algorithm, params) = identifier(algo)?;
    let curve = ec_curve_for_key_algo(algo);
    if kind == KeyKind::Private {
        let mut content = encode(OCTET_STRING, &[key]);
        if let Some(curve) = curve {
            let public = encode(BIT_STRING, &[&[0], &ec_public_point(curve, key)?]);
            let public = encode(EC_PUBLIC, &[&public]);
            content = encode(SEQUENCE, &[&[INTEGER, 1, 1], &content, &public]);
        }
        return Some(pkcs8(algorithm, params, &content));
    }
    let key = match curve {
        Some(curve) => uncompressed_point(curve, key)?,
        None => key.to_vec(),
    };
    let algorithm = encode(SEQUENCE, &[algorithm, params]);
    let key = encode(BIT_STRING, &[&[0], &key]);
    Some(encode(SEQUENCE, &[&algorithm, &key]))
}

/// The encoded algorithm and parameters of a PKCS#8 or SPKI document, and the
/// content of its key. Bytes after the document are ignored, as in Node.
fn parts(mut der: &[u8], kind: KeyKind) -> Option<(&[u8], &[u8], &[u8])> {
    let private = kind == KeyKind::Private;
    let mut info = take(&mut der, SEQUENCE)?;
    if private {
        take(&mut info, INTEGER).filter(|version| matches!(version, [0 | 1]))?;
    }
    let mut params = take(&mut info, SEQUENCE)?;
    let algorithm = next(&mut params).filter(|value| value.tag == OID)?;
    let key = if private {
        take(&mut info, OCTET_STRING)?
    } else {
        only(info, BIT_STRING)?.strip_prefix(&[0])?
    };
    Some((algorithm.encoded, params, key))
}

/// The scalar of an `ECPrivateKey` of `curve`. `None` when it is out of range, or
/// when the key has a public key that is not its own.
fn scalar(curve: EcNamedCurve, key: &EcKey) -> Option<Zeroizing<Vec<u8>>> {
    let digits = only(key.secret, OCTET_STRING)?;
    let zeros = digits.iter().take_while(|&&digit| digit == 0).count();
    let digits = &digits[zeros..];
    let mut scalar = Zeroizing::new(vec![0; ec_curve_private_len(curve)]);
    let start = scalar.len().checked_sub(digits.len())?;
    scalar[start..].copy_from_slice(digits);
    let public = ec_public_point(curve, &scalar)?;
    if !key.public.is_empty() {
        let given = only(only(key.public, EC_PUBLIC)?, BIT_STRING)?.strip_prefix(&[0])?;
        if uncompressed_point(curve, given)? != public {
            return None;
        }
    }
    Some(scalar)
}

/// The bytes a CryptoKey of `algo` holds, from the PKCS#8 of a private key or
/// the SPKI of a public one. An error is the message of Node's DataError.
pub(super) fn bare_key_from_der(
    algo: KeyAlgo,
    kind: KeyKind,
    der: &[u8],
) -> Result<Zeroizing<Vec<u8>>, &'static str> {
    let (algorithm, params) = identifier(algo).ok_or(INVALID)?;
    let (given_algorithm, given_params, key) = parts(der, kind).ok_or(INVALID)?;
    if given_algorithm != algorithm {
        return Err("Invalid key type");
    }
    if given_params != params {
        let no_curve = params.is_empty() || given_params.is_empty();
        return Err(if no_curve {
            INVALID
        } else {
            "Named curve mismatch"
        });
    }
    let bytes = match (ec_curve_for_key_algo(algo), kind) {
        (Some(curve), KeyKind::Private) => {
            let key = only(key, SEQUENCE).and_then(ec_key).ok_or(INVALID)?;
            // The key can name its curve again.
            if key.params.as_ref().is_some_and(|own| own.encoded != params) {
                return Err("Named curve mismatch");
            }
            scalar(curve, &key)
        }
        (Some(curve), _) => uncompressed_point(curve, key).map(Zeroizing::new),
        (None, KeyKind::Private) => only(key, OCTET_STRING).map(|key| Zeroizing::new(key.to_vec())),
        (None, _) => Some(Zeroizing::new(key.to_vec())),
    };
    let length = match algo {
        KeyAlgo::X25519 | KeyAlgo::Ed25519 => Some(32),
        KeyAlgo::X448 => Some(56),
        KeyAlgo::Ed448 => Some(57),
        _ => None,
    };
    bytes
        .filter(|bytes| length.is_none_or(|length| bytes.len() == length))
        .ok_or(INVALID)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALGORITHMS: [(KeyAlgo, usize); 10] = [
        (KeyAlgo::EcdsaP256, 32),
        (KeyAlgo::EcdhP256, 32),
        (KeyAlgo::EcdsaP384, 48),
        (KeyAlgo::EcdhP384, 48),
        (KeyAlgo::EcdsaP521, 66),
        (KeyAlgo::EcdhP521, 66),
        (KeyAlgo::Ed25519, 32),
        (KeyAlgo::X25519, 32),
        (KeyAlgo::Ed448, 57),
        (KeyAlgo::X448, 56),
    ];

    /// A private key and its public one, as a CryptoKey holds them.
    fn pair(algo: KeyAlgo, length: usize, fill: u8) -> (Vec<u8>, Vec<u8>) {
        let mut private = vec![fill; length];
        // Below the order of every curve.
        private[0] = 0;
        let public = public_key_material(algo, &private).unwrap();
        (private, public)
    }

    #[test]
    fn every_bare_key_survives_its_document() {
        for (algo, length) in ALGORITHMS {
            let (private, public) = pair(algo, length, 7);
            for (kind, key) in [(KeyKind::Private, private), (KeyKind::Public, public)] {
                let der = bare_key_to_der(algo, kind, &key).unwrap();
                assert_eq!(*bare_key_from_der(algo, kind, &der).unwrap(), key);
                for cut in 0..der.len() {
                    assert!(bare_key_from_der(algo, kind, &der[..cut]).is_err());
                }
            }
        }
    }

    /// The document of one algorithm or curve is no key of another, and a public
    /// key that is not the scalar's is refused.
    #[test]
    fn a_document_that_does_not_fit_is_refused() {
        let kind = KeyKind::Private;
        let refusal = |algo, der: &[u8]| bare_key_from_der(algo, kind, der).unwrap_err();
        let (private, public) = pair(KeyAlgo::EcdsaP256, 32, 7);
        let der = bare_key_to_der(KeyAlgo::EcdsaP256, kind, &private).unwrap();
        assert_eq!(refusal(KeyAlgo::EcdsaP384, &der), "Named curve mismatch");
        assert_eq!(refusal(KeyAlgo::Ed25519, &der), "Invalid key type");
        let (_, other) = pair(KeyAlgo::EcdsaP256, 32, 8);
        let mut mixed = der[..der.len() - public.len()].to_vec();
        mixed.extend_from_slice(&other);
        assert_eq!(refusal(KeyAlgo::EcdsaP256, &mixed), INVALID);
    }
}
