
#[test]
fn probe_system_roots() {
    let mut trusted = TrustedCertificates::new(RootCertStore::empty(), false);
    let certs = rustls_native_certs::load_native_certs().certs;
    let now = UnixTime::now();
    let mut refused = Vec::new();
    for der in &certs {
        let added = trusted.add(der.clone());
        let parsed = Certificate::from_der(der);
        let verdict = match &parsed {
            Ok(c) => anchor_is_usable(c, 0, now).and_then(|()| may_sign(c)).map_err(|d| d.to_string()),
            Err(e) => Err(format!("parse {e}")),
        };
        if added.is_err() || verdict.is_err() {
            let subject = parsed.map(|c| c.tbs_certificate().subject().to_string()).unwrap_or_default();
            refused.push(format!("{subject}: add {added:?} verdict {verdict:?}"));
        }
    }
    println!("PROBE total {} anchors {} issued {}", certs.len(), trusted.anchors.len(), trusted.issued.len());
    for line in refused { println!("PROBE refused {line}"); }
    let start = std::time::Instant::now();
    for der in &certs { let _ = Certificate::from_der(der).is_ok_and(|p| names_as_issuer(&p, &p)); }
    println!("PROBE parse {:?}", start.elapsed());
}
