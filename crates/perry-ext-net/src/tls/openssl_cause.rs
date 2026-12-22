//! The cause OpenSSL reports for a chain it refuses.
//!
//! Node lets OpenSSL finish the check whatever it finds, so the cause is the
//! last fault met: first the missing root, then each certificate's extensions
//! from the leaf upwards, then signatures and dates from the root downwards.

use super::certificate_cause::{chain_cause, names_as_issuer, signed_by};
use super::trust::{self, Defect, TrustedCertificates};
use rustls::pki_types::{CertificateDer, UnixTime};
use x509_cert::der::{asn1::AnyRef, Decode, Encode};
use x509_cert::Certificate;

/// The chain OpenSSL builds, leaf first, and why it is not trusted.
struct Chain {
    certificates: Vec<Certificate>,
    untrusted: Option<Defect>,
    /// The last certificate's own signature and dates are checked: it is a
    /// root, or an issuer trusted as it is.
    complete: bool,
}

impl TrustedCertificates {
    /// OpenSSL's cause for the chain that [`Self::verify_chain`] refuses with
    /// `error`.
    pub(super) fn cause(
        &self,
        error: &rustls::Error,
        leaf: &CertificateDer<'_>,
        presented: &[CertificateDer<'_>],
        now: UnixTime,
    ) -> Defect {
        let known = chain_cause(error);
        let Some(chain) = self.build_chain(leaf, presented, now) else {
            return known.unwrap_or(Defect::NotTheIssuer);
        };
        let certificates = &chain.certificates;
        let mut cause = chain.untrusted;
        let mut found = |judged: Result<(), Defect>| {
            if let Err(defect) = judged {
                cause = Some(defect);
            }
        };
        found(trust::serves_tls(&certificates[0]));
        found(trust::no_unknown_critical_extension(&certificates[0]));
        for (below, issuer) in certificates[1..].iter().enumerate() {
            found(trust::no_unknown_critical_extension(issuer));
            found(trust::issues_for_servers(issuer, below));
        }
        if known == Some(Defect::NameConstraint) {
            found(Err(Defect::NameConstraint));
        }
        let checked = match (chain.complete, certificates.len()) {
            (true, length) => length,
            (false, 1) => {
                found(Err(Defect::NotTheIssuer));
                1
            }
            (false, length) => length - 1,
        };
        for depth in (0..checked).rev() {
            let certificate = &certificates[depth];
            if let Some(issuer) = certificates.get(depth + 1) {
                found(trust::may_sign(issuer));
                if signed_by(certificate, issuer) == Some(false) {
                    found(Err(Defect::Signature));
                }
            }
            found(trust::is_current(certificate, now));
        }
        cause.or(known).unwrap_or(Defect::Unspecified)
    }

    fn build_chain(
        &self,
        leaf: &CertificateDer<'_>,
        presented: &[CertificateDer<'_>],
        now: UnixTime,
    ) -> Option<Chain> {
        let mut trusted = parse(self.anchors.iter().chain(&self.issued));
        let mut offered = parse(presented);
        let mut certificates = vec![Certificate::from_der(leaf).ok()?];
        let mut any_trusted = self.anchors.contains(leaf);
        loop {
            let current = certificates.last()?;
            let is_root = names_as_issuer(current, current);
            if !is_root && self.is_bundled_issuer_of(current) {
                return Some(Chain {
                    certificates,
                    untrusted: None,
                    complete: true,
                });
            }
            // A trusted issuer comes before an offered one, and a current one
            // before an expired one. After a trusted issuer none is offered.
            let issues = |issuer: &Certificate| !is_root && names_as_issuer(current, issuer);
            let next = trusted
                .iter()
                .position(|issuer| issues(issuer) && trust::is_current(issuer, now).is_ok())
                .or_else(|| trusted.iter().position(issues));
            if let Some(next) = next {
                any_trusted = true;
                certificates.push(trusted.remove(next));
                continue;
            }
            let next = offered.iter().position(issues).filter(|_| !any_trusted);
            if let Some(next) = next {
                certificates.push(offered.remove(next));
                continue;
            }
            let trusted_end = any_trusted && (is_root || self.partial_chain);
            let untrusted = match (is_root, certificates.len()) {
                _ if trusted_end => None,
                (true, 1) => Some(Defect::SelfSigned),
                (true, _) => Some(Defect::SelfSignedInChain),
                (false, _) if any_trusted => Some(Defect::NoSelfSignedRoot),
                (false, _) => Some(Defect::NoLocalIssuer),
            };
            return Some(Chain {
                certificates,
                untrusted,
                complete: is_root || trusted_end,
            });
        }
    }

    /// A bundled root is a name and a key without a certificate.
    fn is_bundled_issuer_of(&self, certificate: &Certificate) -> bool {
        self.anchors_named(certificate)
            .is_some_and(|mut named| named.any(|index| index < self.bundled))
    }

    /// The indices in `roots` of the anchors with the name of `certificate`'s
    /// issuer.
    fn anchors_named(&self, certificate: &Certificate) -> Option<impl Iterator<Item = usize> + '_> {
        let issuer = certificate.tbs_certificate().issuer().to_der().ok()?;
        // webpki keeps the contents of the name's SEQUENCE.
        let issuer = AnyRef::from_der(&issuer).ok()?.value().to_vec();
        let roots = self.roots.roots.iter().enumerate();
        Some(
            roots
                .filter(move |(_, root)| root.subject.as_ref() == issuer)
                .map(|(index, _)| index),
        )
    }

    /// The issuers of `chain`'s leaf up to the root, as consecutive DER: those
    /// the peer sent, then the trusted ones, as in Node's detailed
    /// `getPeerCertificate()`. A bundled root has no certificate to give.
    pub(crate) fn issuers_of(&self, chain: &[Vec<u8>]) -> Vec<u8> {
        let mut found = Vec::new();
        let Some((leaf, offered)) = chain.split_first() else {
            return found;
        };
        let read = |der: &[u8]| Some((Certificate::from_der(der).ok()?, der.to_vec()));
        let Some((mut current, _)) = read(leaf) else {
            return found;
        };
        let mut offered: Vec<_> = offered.iter().filter_map(|der| read(der)).collect();
        // A cycle of trusted certificates ends at the length no chain reaches.
        for _ in 0..16 {
            if names_as_issuer(&current, &current) {
                break;
            }
            let sent = offered
                .iter()
                .position(|(issuer, _)| names_as_issuer(&current, issuer))
                .map(|index| offered.remove(index));
            let next = sent.or_else(|| {
                let anchors = self
                    .anchors_named(&current)?
                    .filter_map(|index| self.anchors.get(index.checked_sub(self.bundled)?));
                anchors
                    .chain(&self.issued)
                    .filter_map(|der| read(der))
                    .find(|(issuer, _)| names_as_issuer(&current, issuer))
            });
            let Some((issuer, der)) = next else {
                break;
            };
            found.extend(der);
            current = issuer;
        }
        found
    }
}

fn parse<'a, 'd: 'a>(
    certificates: impl IntoIterator<Item = &'a CertificateDer<'d>>,
) -> Vec<Certificate> {
    certificates
        .into_iter()
        .filter_map(|der| Certificate::from_der(der).ok())
        .collect()
}
