//! Node's `tls.checkServerIdentity`, on the certificate itself.

use rustls::pki_types::{CertificateDer, ServerName};
use rustls::{CertificateError, Error};
use x509_cert::der::asn1::{Ia5StringRef, PrintableStringRef, TeletexStringRef, Utf8StringRef};
use x509_cert::der::Decode;
use x509_cert::ext::pkix::{name::GeneralName, SubjectAltName};

use super::certificate_cause::extension;

/// Whether `leaf` names `server`: one of its subjectAltNames, or a subject
/// Common Name when it has no DNS name. webpki reads neither a Common Name nor
/// a v1 certificate.
///
/// The error lists the certificate's names in webpki's `Debug` spelling, plus
/// `CommonName("x")`, for `turnloop_tls::altname_reason`.
pub fn verify_server_name(leaf: &CertificateDer<'_>, server: &ServerName<'_>) -> Result<(), Error> {
    let certificate = x509_cert::Certificate::from_der(leaf)
        .map_err(|_| Error::InvalidCertificate(CertificateError::BadEncoding))?;
    let tbs = certificate.tbs_certificate();
    let names = extension::<SubjectAltName>(tbs).map_or_else(Vec::new, |names| names.0);
    // Names that do not decode leave the certificate without a usable one.
    let unread = names.is_empty()
        && tbs
            .extensions()
            .into_iter()
            .flatten()
            .any(|extension| extension.extn_id.to_string() == "2.5.29.17");
    let dns: Vec<&str> = names
        .iter()
        .filter_map(|name| match name {
            GeneralName::DnsName(name) => Some(name.as_str()),
            _ => None,
        })
        .collect();
    let common: Vec<String> = if dns.is_empty() && !unread {
        common_names(tbs.subject())
    } else {
        Vec::new()
    };
    let named = match server {
        ServerName::IpAddress(ip) => {
            let ip = std::net::IpAddr::from(*ip);
            names.iter().any(|name| match name {
                GeneralName::IpAddress(bytes) => address(bytes.as_bytes()) == Some(ip),
                _ => false,
            })
        }
        ServerName::DnsName(host) => dns
            .iter()
            .copied()
            .chain(common.iter().map(String::as_str))
            .any(|pattern| dns_name_matches(host.as_ref(), pattern)),
        _ => false,
    };
    if named {
        return Ok(());
    }
    let presented = names
        .iter()
        .filter_map(|name| match name {
            GeneralName::DnsName(name) => Some(format!("DnsName({:?})", name.as_str())),
            GeneralName::Rfc822Name(name) => Some(format!("Rfc822Name({:?})", name.as_str())),
            GeneralName::UniformResourceIdentifier(uri) => {
                Some(format!("UniformResourceIdentifier({:?})", uri.as_str()))
            }
            GeneralName::IpAddress(bytes) => {
                address(bytes.as_bytes()).map(|ip| format!("IpAddress({ip})"))
            }
            _ => None,
        })
        .chain(common.iter().map(|name| format!("CommonName({name:?})")))
        .collect();
    Err(Error::InvalidCertificate(
        CertificateError::NotValidForNameContext {
            expected: server.to_owned(),
            presented,
        },
    ))
}

fn address(bytes: &[u8]) -> Option<std::net::IpAddr> {
    <[u8; 4]>::try_from(bytes)
        .map(std::net::IpAddr::from)
        .or_else(|_| <[u8; 16]>::try_from(bytes).map(std::net::IpAddr::from))
        .ok()
}

fn common_names(subject: &x509_cert::name::Name) -> Vec<String> {
    subject
        .iter_rdn()
        .flat_map(|rdn| rdn.iter())
        .filter(|attribute| attribute.oid.to_string() == "2.5.4.3")
        .filter_map(|attribute| {
            let value = &attribute.value;
            value
                .decode_as::<Utf8StringRef<'_>>()
                .map(|text| text.as_str().to_string())
                .or_else(|_| {
                    value
                        .decode_as::<PrintableStringRef<'_>>()
                        .map(|text| text.as_str().to_string())
                })
                .or_else(|_| {
                    value
                        .decode_as::<Ia5StringRef<'_>>()
                        .map(|text| text.as_str().to_string())
                })
                .or_else(|_| {
                    value
                        .decode_as::<TeletexStringRef<'_>>()
                        .map(|text| text.as_str().to_string())
                })
                .ok()
        })
        .collect()
}

/// Node's `check(hostParts, pattern, true)`: one `*` in the first label,
/// beside literal text or alone, never directly under a top-level domain.
fn dns_name_matches(host: &str, pattern: &str) -> bool {
    if !pattern.bytes().all(|byte| matches!(byte, 0x21..=0x7f)) {
        return false;
    }
    let labels = |name: &str| -> Vec<String> {
        let name = name.strip_suffix('.').unwrap_or(name).to_ascii_lowercase();
        name.split('.').map(str::to_string).collect()
    };
    let (host, pattern) = (labels(host), labels(pattern));
    if host.len() != pattern.len()
        || pattern.iter().any(String::is_empty)
        || host[1..] != pattern[1..]
    {
        return false;
    }
    let (label, first) = (&host[0], &pattern[0]);
    if !first.contains('*') || first.contains("xn--") {
        return label == first;
    }
    let mut parts = first.split('*');
    let (Some(prefix), Some(suffix), None) = (parts.next(), parts.next(), parts.next()) else {
        return false;
    };
    pattern.len() > 2
        && prefix.len() + suffix.len() <= label.len()
        && label.starts_with(prefix)
        && label.ends_with(suffix)
}

#[cfg(test)]
mod tests {
    use super::dns_name_matches;

    // Node 26.12.1's `tls.checkServerIdentity` for the same pairs.
    #[test]
    fn names_match_as_in_node() {
        for (host, pattern, matches) in [
            ("a.example.com", "a.example.com", true),
            ("A.Example.com", "a.example.COM.", true),
            ("a.example.com", "*.example.com", true),
            ("a.b.example.com", "*.example.com", false),
            ("example.com", "*.example.com", false),
            ("foo.example.com", "f*.example.com", true),
            ("foo.example.com", "f*o.example.com", true),
            ("fo.example.com", "fo*o.example.com", false),
            ("goo.example.com", "f*.example.com", false),
            ("a.example.com", "*.*.com", false),
            ("a.example.com", "**.example.com", false),
            ("example.com", "*.com", false),
            ("a.localhost", "*.localhost", false),
            ("a..com", "a..com", false),
            ("xn--a.example.com", "xn--*.example.com", false),
            ("a.example.com", "", false),
            ("a b.example.com", "a b.example.com", false),
        ] {
            assert_eq!(dns_name_matches(host, pattern), matches, "{host} {pattern}");
        }
    }
}
