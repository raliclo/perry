//! The certificates a client trusts, judged as OpenSSL judges them.
//!
//! webpki takes a trust anchor as a bare name and key: it accepts an anchor
//! that is an intermediate, has expired or may not issue certificates, and it
//! ignores `keyUsage` everywhere. OpenSSL checks the anchor like any other
//! certificate of the chain and, without `allowPartialTrustChain`, ends the
//! chain only at a self-signed one.

use super::certificate_cause::{extension, names_as_issuer};
use rustls::pki_types::{CertificateDer, UnixTime};
use rustls::{CertificateError, RootCertStore};
use std::cell::Cell;
use std::sync::Arc;
use x509_cert::der::Decode;
use x509_cert::ext::pkix::{BasicConstraints, ExtendedKeyUsage, KeyUsage};
use x509_cert::{Certificate, Version};

/// Why OpenSSL refuses a chain that webpki accepts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Defect {
    Expired,
    NotYetValid,
    NotTheIssuer,
    NoSelfSignedRoot,
    Purpose,
    CannotSign,
    Critical,
    PathLength,
}

impl Defect {
    /// Node's `err.code`.
    pub(crate) fn code(self) -> &'static str {
        match self {
            Defect::Expired => "CERT_HAS_EXPIRED",
            Defect::NotYetValid => "CERT_NOT_YET_VALID",
            Defect::NotTheIssuer => "UNABLE_TO_VERIFY_LEAF_SIGNATURE",
            Defect::NoSelfSignedRoot => "UNABLE_TO_GET_ISSUER_CERT",
            Defect::Purpose => "INVALID_PURPOSE",
            Defect::CannotSign | Defect::Critical => "UNSPECIFIED",
            Defect::PathLength => "PATH_LENGTH_EXCEEDED",
        }
    }
}

impl std::fmt::Display for Defect {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Defect::Expired => "certificate has expired",
            Defect::NotYetValid => "certificate is not yet valid",
            Defect::NotTheIssuer => "unable to verify the first certificate",
            Defect::NoSelfSignedRoot => "unable to get issuer certificate",
            Defect::Purpose => "unsuitable certificate purpose",
            Defect::CannotSign => "key usage does not include certificate signing",
            Defect::Critical => "unhandled critical extension",
            Defect::PathLength => "path length constraint exceeded",
        })
    }
}

impl std::error::Error for Defect {}

impl From<Defect> for rustls::Error {
    fn from(defect: Defect) -> Self {
        rustls::Error::InvalidCertificate(match defect {
            Defect::Expired => CertificateError::Expired,
            Defect::NotYetValid => CertificateError::NotValidYet,
            Defect::NotTheIssuer => CertificateError::UnknownIssuer,
            other => CertificateError::Other(rustls::OtherError(Arc::new(other))),
        })
    }
}

/// A client's trusted certificates: a bundled root set, taken as it is, and the
/// certificates of `ca` or of the system store.
#[derive(Debug)]
pub struct TrustedCertificates {
    /// `bundled` anchors without a certificate, then one per `anchors` entry.
    roots: RootCertStore,
    bundled: usize,
    anchors: Vec<CertificateDer<'static>>,
    /// Trusted certificates another one issued. They complete a chain to an
    /// anchor, whether or not the peer sends them, and do not end one.
    issued: Vec<CertificateDer<'static>>,
    issued_roots: RootCertStore,
    partial_chain: bool,
}

impl TrustedCertificates {
    /// `partial_chain` is Node's `allowPartialTrustChain`: any trusted
    /// certificate ends a chain.
    pub fn new(bundled: RootCertStore, partial_chain: bool) -> Self {
        Self {
            bundled: bundled.len(),
            roots: bundled,
            anchors: Vec::new(),
            issued: Vec::new(),
            issued_roots: RootCertStore::empty(),
            partial_chain,
        }
    }

    pub fn add(&mut self, certificate: CertificateDer<'static>) -> Result<(), rustls::Error> {
        let ends_a_chain = self.partial_chain
            || Certificate::from_der(&certificate)
                .is_ok_and(|parsed| names_as_issuer(&parsed, &parsed));
        if ends_a_chain {
            self.roots.add(certificate.clone())?;
            self.anchors.push(certificate);
        } else {
            self.issued_roots.add(certificate.clone())?;
            self.issued.push(certificate);
        }
        Ok(())
    }

    /// Adds one `ca` entry. Like Node, it stops at the first certificate that
    /// does not parse and keeps the ones before it.
    pub fn add_pem(&mut self, pem: &[u8]) {
        for certificate in rustls_pemfile::certs(&mut &*pem).map_while(Result::ok) {
            if self.add(certificate).is_err() {
                break;
            }
        }
    }

    pub fn is_empty(&self) -> bool {
        self.roots.is_empty() && self.issued.is_empty()
    }

    /// The anchors whose own certificate lets them issue a leaf directly.
    pub fn issuing_anchors(&self, now: UnixTime) -> impl Iterator<Item = &CertificateDer<'_>> {
        self.anchors.iter().filter(move |der| {
            Certificate::from_der(der).is_ok_and(|anchor| {
                may_sign(&anchor).is_ok() && anchor_is_usable(&anchor, 0, now).is_ok()
            })
        })
    }

    /// Whether `leaf` chains to a trusted certificate at `now`, for a TLS
    /// server. The name is not checked.
    pub fn verify_chain(
        &self,
        leaf: &CertificateDer<'_>,
        presented: &[CertificateDer<'_>],
        now: UnixTime,
    ) -> Result<(), rustls::Error> {
        let parsed = rustls::server::ParsedCertificate::try_from(leaf)?;
        if self.anchors.iter().any(|anchor| anchor == leaf) {
            // The chain is the leaf alone, which webpki refuses when it is a CA.
            return trusted_leaf(leaf, now).map_err(Into::into);
        }
        let issuers: Vec<CertificateDer<'_>> = presented
            .iter()
            .chain(&self.issued)
            .map(|certificate| CertificateDer::from(certificate.as_ref()))
            .collect();
        let algorithms = super::signature_algorithms().all;
        let defect = Cell::new(None);
        let accepted = webpki::EndEntityCert::try_from(leaf).is_ok_and(|leaf| {
            leaf.verify_for_usage(
                algorithms,
                &self.roots.roots,
                &issuers,
                now,
                webpki::KeyUsage::server_auth(),
                None,
                Some(&|path| {
                    self.check_path(path, now).map_err(|found| {
                        defect.set(defect.get().or(Some(found)));
                        webpki::Error::UnknownIssuer
                    })
                }),
            )
            .is_ok()
        });
        if accepted {
            return Ok(());
        }
        let chain_to = |roots| {
            rustls::client::verify_server_cert_signed_by_trust_anchor(
                &parsed, roots, &issuers, now, algorithms,
            )
        };
        match chain_to(&self.roots) {
            Ok(()) => Err(defect.get().unwrap_or(Defect::NotTheIssuer).into()),
            Err(rustls::Error::InvalidCertificate(CertificateError::UnknownIssuer))
                if !self.issued.is_empty() && chain_to(&self.issued_roots).is_ok() =>
            {
                Err(Defect::NoSelfSignedRoot.into())
            }
            Err(error) => Err(error),
        }
    }

    /// What OpenSSL checks along a path that webpki accepts.
    fn check_path(&self, path: &webpki::VerifiedPath<'_>, now: UnixTime) -> Result<(), Defect> {
        let anchor = self
            .roots
            .roots
            .iter()
            .position(|root| std::ptr::eq(root, path.anchor()))
            .and_then(|index| self.anchors.get(index.checked_sub(self.bundled)?));
        let certificates = std::iter::once(path.end_entity().der())
            .chain(path.intermediate_certificates().map(|issuer| issuer.der()))
            .chain(anchor.map(|der| CertificateDer::from(der.as_ref())))
            .map(|der| Certificate::from_der(&der).map_err(|_| Defect::Purpose))
            .collect::<Result<Vec<_>, _>>()?;
        serves_tls(&certificates[0])?;
        if anchor.is_some() {
            let (anchor, below) = certificates.split_last().ok_or(Defect::NotTheIssuer)?;
            let intermediates = below[1..]
                .iter()
                .filter(|issuer| !names_as_issuer(issuer, issuer))
                .count();
            anchor_is_usable(anchor, intermediates, now)?;
        }
        for pair in certificates.windows(2) {
            if !names_as_issuer(&pair[0], &pair[1]) {
                return Err(Defect::NotTheIssuer);
            }
            may_sign(&pair[1])?;
        }
        Ok(())
    }
}

/// An extension that does not decode makes the certificate unusable.
fn checked<T>(certificate: &Certificate) -> Result<Option<T>, Defect>
where
    T: x509_cert::der::oid::AssociatedOid + for<'a> Decode<'a>,
{
    let tbs = certificate.tbs_certificate();
    let present = tbs
        .extensions()
        .is_some_and(|all| all.iter().any(|extension| extension.extn_id == T::OID));
    match extension::<T>(tbs) {
        None if present => Err(Defect::Purpose),
        found => Ok(found),
    }
}

/// A trusted certificate the server presents as its own.
fn trusted_leaf(leaf: &CertificateDer<'_>, now: UnixTime) -> Result<(), Defect> {
    let leaf = Certificate::from_der(leaf).map_err(|_| Defect::Purpose)?;
    no_unknown_critical_extension(&leaf)?;
    serves_tls(&leaf)?;
    is_current(&leaf, now)
}

fn serves_tls(leaf: &Certificate) -> Result<(), Defect> {
    let usable = checked::<KeyUsage>(leaf)?.is_none_or(|usage| {
        usage.digital_signature() || usage.key_encipherment() || usage.key_agreement()
    });
    if !usable {
        return Err(Defect::Purpose);
    }
    for_servers(leaf)
}

/// `serverAuth`, or one of the two older usages OpenSSL takes for it.
fn for_servers(certificate: &Certificate) -> Result<(), Defect> {
    const SERVER_USAGES: [&str; 3] = [
        "1.3.6.1.5.5.7.3.1",
        "1.3.6.1.4.1.311.10.3.3",
        "2.16.840.1.113730.4.1",
    ];
    checked::<ExtendedKeyUsage>(certificate)?
        .is_none_or(|usages| {
            usages
                .0
                .iter()
                .any(|usage| SERVER_USAGES.contains(&usage.to_string().as_str()))
        })
        .then_some(())
        .ok_or(Defect::Purpose)
}

fn may_sign(issuer: &Certificate) -> Result<(), Defect> {
    checked::<KeyUsage>(issuer)?
        .is_none_or(|usage| usage.key_cert_sign())
        .then_some(())
        .ok_or(Defect::CannotSign)
}

fn is_current(certificate: &Certificate, now: UnixTime) -> Result<(), Defect> {
    let validity = certificate.tbs_certificate().validity();
    if now.as_secs() < validity.not_before.to_unix_duration().as_secs() {
        return Err(Defect::NotYetValid);
    }
    if now.as_secs() > validity.not_after.to_unix_duration().as_secs() {
        return Err(Defect::Expired);
    }
    Ok(())
}

/// The checks webpki makes on an intermediate and not on an anchor.
/// `intermediates` counts those between the anchor and the leaf.
fn anchor_is_usable(
    anchor: &Certificate,
    intermediates: usize,
    now: UnixTime,
) -> Result<(), Defect> {
    no_unknown_critical_extension(anchor)?;
    let tbs = anchor.tbs_certificate();
    let constraints = checked::<BasicConstraints>(anchor)?;
    // Without basicConstraints, OpenSSL takes a self-signed v1 certificate, or
    // one whose key usage says it signs others.
    let is_ca = match &constraints {
        Some(constraints) => constraints.ca,
        None => {
            tbs.version() == Version::V1 && names_as_issuer(anchor, anchor)
                || checked::<KeyUsage>(anchor)?.is_some_and(|usage| usage.key_cert_sign())
        }
    };
    if !is_ca {
        return Err(Defect::Purpose);
    }
    for_servers(anchor)?;
    if constraints
        .and_then(|constraints| constraints.path_len_constraint)
        .is_some_and(|limit| intermediates > usize::from(limit))
    {
        return Err(Defect::PathLength);
    }
    is_current(anchor, now)
}

/// OpenSSL's `X509_supported_extension`.
fn no_unknown_critical_extension(certificate: &Certificate) -> Result<(), Defect> {
    const SUPPORTED: [&str; 15] = [
        "2.5.29.14",
        "2.5.29.15",
        "2.5.29.17",
        "2.5.29.19",
        "2.5.29.30",
        "2.5.29.31",
        "2.5.29.32",
        "2.5.29.33",
        "2.5.29.35",
        "2.5.29.36",
        "2.5.29.37",
        "2.5.29.54",
        "1.3.6.1.5.5.7.1.7",
        "1.3.6.1.5.5.7.1.8",
        "2.16.840.1.113730.1.1",
    ];
    let mut extensions = certificate
        .tbs_certificate()
        .extensions()
        .into_iter()
        .flatten();
    if extensions.any(|extension| {
        extension.critical && !SUPPORTED.contains(&extension.extn_id.to_string().as_str())
    }) {
        return Err(Defect::Critical);
    }
    Ok(())
}

#[cfg(test)]
#[path = "trust_tests.rs"]
mod tests;
