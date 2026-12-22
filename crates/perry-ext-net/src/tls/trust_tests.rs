//! Chains of `tests/parity/node-suite/tls/fixtures/trust-certs.pem`, whose
//! signatures all verify. The parity case handshake/trusted-issuer-checks.ts
//! compares the same shapes with Node end to end.

use super::*;
use std::time::Duration;

fn certificate(name: &str) -> CertificateDer<'static> {
    let bundle = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/parity/node-suite/tls/fixtures/trust-certs.pem"
    ));
    let pem = bundle
        .split("== ")
        .find_map(|part| part.strip_prefix(name)?.strip_prefix('\n'))
        .unwrap_or_else(|| panic!("no certificate {name}"));
    let der = rustls_pemfile::certs(&mut pem.as_bytes()).next();
    der.unwrap().unwrap()
}

fn trusting(names: &str, partial_chain: bool) -> TrustedCertificates {
    let mut trusted = TrustedCertificates::new(RootCertStore::empty(), partial_chain);
    for name in names.split_whitespace() {
        trusted.add(certificate(name)).unwrap();
    }
    trusted
}

fn judge(trusted: &TrustedCertificates, chain: &str, now: UnixTime) -> Result<(), &'static str> {
    let chain: Vec<_> = chain.split_whitespace().map(certificate).collect();
    trusted
        .verify_chain(&chain[0], &chain[1..], now)
        .map_err(|error| crate::turnloop_tls::node_code(&error))
}

// The expired certificates were valid in January 2020, the others were not yet.
fn in_january_2020() -> UnixTime {
    UnixTime::since_unix_epoch(Duration::from_secs(1_579_000_000))
}

#[test]
fn an_issued_certificate_completes_a_chain_but_does_not_end_one() {
    let now = UnixTime::now();
    let no_root = Err("UNABLE_TO_GET_ISSUER_CERT");
    for (trusted, chain, expected) in [
        ("root intermediate", "leaf-by-intermediate", Ok(())),
        ("cross root", "leaf-by-new-root", Ok(())),
        ("intermediate", "leaf-by-intermediate intermediate", no_root),
        (
            "intermediate",
            "leaf-by-intermediate intermediate root",
            no_root,
        ),
        ("cross", "leaf-by-new-root", no_root),
    ] {
        assert_eq!(
            judge(&trusting(trusted, false), chain, now),
            expected,
            "{chain} trusting {trusted}"
        );
        assert_eq!(
            judge(&trusting(trusted, true), chain, now),
            Ok(()),
            "{chain} trusting {trusted}, partial"
        );
    }
    for leaf in ["leaf", "ca-leaf"] {
        assert!(judge(&trusting(leaf, false), leaf, now).is_err(), "{leaf}");
        assert_eq!(judge(&trusting(leaf, true), leaf, now), Ok(()), "{leaf}");
    }
}

#[test]
fn an_anchor_is_checked_like_any_issuer() {
    let now = UnixTime::now();
    for (trusted, chain, expected) in [
        ("no-sign-root", "leaf-by-no-sign-root", "UNSPECIFIED"),
        ("not-ca-root", "leaf-by-not-ca-root", "INVALID_PURPOSE"),
        ("expired-root", "leaf-by-expired-root", "CERT_HAS_EXPIRED"),
        ("client-root", "leaf-by-client-root", "INVALID_PURPOSE"),
        ("critical-root", "leaf-by-critical-root", "UNSPECIFIED"),
        (
            "path-root",
            "leaf-by-path-intermediate path-intermediate",
            "PATH_LENGTH_EXCEEDED",
        ),
        ("twin", "leaf", "UNABLE_TO_VERIFY_LEAF_SIGNATURE"),
    ] {
        let judged = judge(&trusting(trusted, false), chain, now);
        assert_eq!(judged, Err(expected), "{chain} trusting {trusted}");
    }
    // One usable anchor is enough, wherever it stands among unusable ones.
    for trusted in ["twin root", "root twin", "expired-root root"] {
        assert_eq!(judge(&trusting(trusted, false), "leaf", now), Ok(()));
    }
    // The validity compared is the one at the time given.
    let expired = trusting("expired-root", false);
    let judged = judge(&expired, "leaf-by-expired-root", in_january_2020());
    assert_eq!(judged, Err("CERT_NOT_YET_VALID"), "the leaf");
    assert_eq!(expired.issuing_anchors(now).count(), 0);
    assert_eq!(expired.issuing_anchors(in_january_2020()).count(), 1);
}

#[test]
fn a_bundled_root_has_no_certificate_to_check() {
    let mut bundled = RootCertStore::empty();
    bundled.add(certificate("root")).unwrap();
    let mut trusted = TrustedCertificates::new(bundled, false);
    trusted.add(certificate("expired-root")).unwrap();
    let now = UnixTime::now();
    assert_eq!(judge(&trusted, "leaf", now), Ok(()));
    assert_eq!(
        judge(&trusted, "leaf-by-expired-root", now),
        Err("CERT_HAS_EXPIRED"),
        "an added certificate is checked beside a bundled one"
    );
    assert_eq!(
        judge(
            &trusted,
            "leaf-by-no-sign-intermediate no-sign-intermediate",
            now
        ),
        Err("UNSPECIFIED"),
        "an intermediate is checked under a bundled root"
    );
    assert_eq!(
        judge(&trusted, "leaf-crl-usage", now),
        Err("INVALID_PURPOSE")
    );
}

#[test]
fn a_trusted_leaf_must_still_serve_tls() {
    let now = UnixTime::now();
    for (leaf, expected) in [
        ("self-signed", Ok(())),
        ("self-signed-ca", Ok(())),
        ("self-signed-ca-usage", Err("INVALID_PURPOSE")),
        ("self-signed-ca-client", Err("INVALID_PURPOSE")),
    ] {
        assert_eq!(judge(&trusting(leaf, false), leaf, now), expected, "{leaf}");
    }
    let leaf = "self-signed-ca";
    assert_eq!(
        judge(&trusting(leaf, false), leaf, in_january_2020()),
        Err("CERT_NOT_YET_VALID")
    );
}

#[test]
fn a_pem_bundle_is_read_up_to_its_first_broken_certificate() {
    let bundle = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/parity/node-suite/tls/fixtures/cause-ca.pem"
    ));
    let broken = "-----BEGIN CERTIFICATE-----\nAAAA\n-----END CERTIFICATE-----\n";
    for (pem, kept) in [
        (format!("{bundle}{broken}"), 1),
        (format!("{broken}{bundle}"), 0),
        ("not a certificate".to_string(), 0),
    ] {
        let mut trusted = trusting("", false);
        trusted.add_pem(pem.as_bytes());
        assert_eq!(trusted.anchors.len(), kept, "{pem}");
    }
}
