//! Preserve rejection while attaching a precise Node certificate cause.

use super::trust::Defect;
use std::sync::Arc;
use x509_cert::certificate::TbsCertificate;
use x509_cert::der::{asn1::AnyRef, oid::AssociatedOid, Decode, Encode};
use x509_cert::ext::pkix::{AuthorityKeyIdentifier, SubjectKeyIdentifier};

struct SelfSignedCa {
    original: rustls::OtherError,
}

// Keep the original diagnostic text; only the exposed cause code changes.
impl std::fmt::Debug for SelfSignedCa {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Debug::fmt(self.original.0.as_ref(), f)
    }
}

impl std::fmt::Display for SelfSignedCa {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.original.0.as_ref(), f)
    }
}

impl std::error::Error for SelfSignedCa {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(self.original.0.as_ref())
    }
}

pub(super) fn classify(error: rustls::Error, certificate: &[u8]) -> rustls::Error {
    if !super::is_ca_used_as_end_entity(&error)
        || !verified_self_signature(certificate).unwrap_or(false)
    {
        return error;
    }
    match error {
        rustls::Error::InvalidCertificate(rustls::CertificateError::Other(original)) => {
            rustls::Error::InvalidCertificate(rustls::CertificateError::Other(rustls::OtherError(
                Arc::new(SelfSignedCa { original }),
            )))
        }
        other => other,
    }
}

pub(crate) fn node_cause_code(error: &rustls::Error) -> Option<&'static str> {
    match error {
        rustls::Error::InvalidCertificate(rustls::CertificateError::Other(other))
            if other.0.downcast_ref::<SelfSignedCa>().is_some() =>
        {
            Some("DEPTH_ZERO_SELF_SIGNED_CERT")
        }
        _ => chain_defect(error).map(Defect::code),
    }
}

/// OpenSSL's cause for a chain that webpki accepts and Node does not.
pub(crate) fn chain_defect(error: &rustls::Error) -> Option<Defect> {
    match error {
        rustls::Error::InvalidCertificate(rustls::CertificateError::Other(other)) => {
            other.0.downcast_ref::<Defect>().copied()
        }
        _ => None,
    }
}

/// OpenSSL's `X509_check_issued`: the issuer's name, then the authority key
/// identifier, which tells apart two issuers with one name. An identifier
/// either certificate lacks does not count against the pair.
pub(super) fn names_as_issuer(
    certificate: &x509_cert::Certificate,
    issuer: &x509_cert::Certificate,
) -> bool {
    let (tbs, issuer) = (certificate.tbs_certificate(), issuer.tbs_certificate());
    if tbs.issuer() != issuer.subject() {
        return false;
    }
    let Some(authority) = extension::<AuthorityKeyIdentifier>(tbs) else {
        return true;
    };
    let same_key = match (
        authority.key_identifier,
        extension::<SubjectKeyIdentifier>(issuer),
    ) {
        (Some(authority), Some(subject)) => authority == subject.0,
        _ => true,
    };
    same_key
        && authority
            .authority_cert_serial_number
            .is_none_or(|serial| serial == *issuer.serial_number())
}

pub(super) fn extension<T: AssociatedOid + for<'a> Decode<'a>>(tbs: &TbsCertificate) -> Option<T> {
    let extension = tbs
        .extensions()?
        .iter()
        .find(|extension| extension.extn_id == T::OID)?;
    T::from_der(extension.extn_value.as_bytes()).ok()
}

/// What webpki's error says is wrong; `None` for a chain without an issuer.
pub(super) fn chain_cause(error: &rustls::Error) -> Option<Defect> {
    use rustls::CertificateError as Cause;
    if let Some(defect) = chain_defect(error) {
        return Some(defect);
    }
    let rustls::Error::InvalidCertificate(cause) = error else {
        return None;
    };
    Some(match cause {
        Cause::UnknownIssuer => return None,
        Cause::Expired | Cause::ExpiredContext { .. } => Defect::Expired,
        Cause::NotValidYet | Cause::NotValidYetContext { .. } => Defect::NotYetValid,
        Cause::BadSignature => Defect::Signature,
        Cause::InvalidPurpose | Cause::InvalidPurposeContext { .. } => Defect::Purpose,
        Cause::Other(other) => match other.0.to_string().as_str() {
            // webpki refuses a CA as the leaf before it looks for the issuer.
            "CaUsedAsEndEntity" => return None,
            "EndEntityUsedAsCa" => Defect::Purpose,
            "PathLenConstraintViolated" => Defect::PathLength,
            "UnsupportedCriticalExtension" => Defect::Critical,
            "NameConstraintViolation" => Defect::NameConstraint,
            _ => Defect::Unspecified,
        },
        _ => Defect::Unspecified,
    })
}

thread_local! {
    static REFUSAL: std::cell::Cell<Option<Defect>> = const { std::cell::Cell::new(None) };
}

/// Hand OpenSSL's cause for a refused chain past rustls, whose own error, and
/// with it the TLS alert, stays what it is. The verifier runs inside the
/// session's step, which takes the cause back with [`take_refusal`].
pub(super) fn record_refusal(cause: Defect) {
    REFUSAL.set(Some(cause));
}

pub(crate) fn take_refusal() -> Option<Defect> {
    REFUSAL.take()
}

fn verified_self_signature(der: &[u8]) -> Option<bool> {
    let certificate = x509_cert::Certificate::from_der(der).ok()?;
    let tbs = certificate.tbs_certificate();
    if tbs.issuer() != tbs.subject() || tbs.signature() != certificate.signature_algorithm() {
        return Some(false);
    }
    signed_by(&certificate, &certificate)
}

/// `None` when this build has no algorithm for the signature.
pub(super) fn signed_by(
    certificate: &x509_cert::Certificate,
    issuer: &x509_cert::Certificate,
) -> Option<bool> {
    let signed = certificate.tbs_certificate().to_der().ok()?;
    let issuer_key = issuer.tbs_certificate().subject_public_key_info();
    let public_key = issuer_key.subject_public_key.as_bytes()?;
    let signature = certificate.signature().as_bytes()?;
    let key_algorithm = issuer_key.algorithm.to_der().ok()?;
    let signature_algorithm = certificate.signature_algorithm().to_der().ok()?;
    // rustls algorithm identifiers contain the SEQUENCE contents, not its TLV.
    let key_algorithm = AnyRef::from_der(&key_algorithm).ok()?;
    let signature_algorithm = AnyRef::from_der(&signature_algorithm).ok()?;
    let mut known = super::signature_algorithms()
        .all
        .iter()
        .filter(|algorithm| {
            algorithm.public_key_alg_id().as_ref() == key_algorithm.value()
                && algorithm.signature_alg_id().as_ref() == signature_algorithm.value()
        })
        .peekable();
    known.peek()?;
    Some(known.any(|algorithm| {
        algorithm
            .verify_signature(public_key, &signed, signature)
            .is_ok()
    }))
}
