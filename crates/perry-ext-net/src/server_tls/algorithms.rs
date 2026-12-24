//! `ciphers`, `sigalgs` and `ecdhCurve`: what a server takes of what rustls
//! has. A name that OpenSSL knows and rustls lacks is left out, so its clients
//! are refused, never served with something else.

use std::sync::Arc;

use rustls::crypto::ring::{cipher_suite as suite, kx_group};
use rustls::crypto::{CryptoProvider, SupportedKxGroup};
use rustls::pki_types::SubjectPublicKeyInfoDer;
use rustls::sign::{Signer, SigningKey};
use rustls::{SignatureAlgorithm, SignatureScheme, SupportedCipherSuite, SupportedProtocolVersion};

use super::{OptionError, ServerOptions};

/// The TLS 1.2 suites with OpenSSL's name, and the keywords of its cipher
/// strings that select each one beside [`EVERY`].
static TLS12: [(SupportedCipherSuite, &str, &[&str]); 6] = [
    (
        suite::TLS_ECDHE_ECDSA_WITH_AES_256_GCM_SHA384,
        "ECDHE-ECDSA-AES256-GCM-SHA384",
        &["aECDSA", "ECDSA", "AES", "AES256", "AESGCM", "FIPS"],
    ),
    (
        suite::TLS_ECDHE_RSA_WITH_AES_256_GCM_SHA384,
        "ECDHE-RSA-AES256-GCM-SHA384",
        &["aRSA", "AES", "AES256", "AESGCM", "FIPS"],
    ),
    (
        suite::TLS_ECDHE_ECDSA_WITH_CHACHA20_POLY1305_SHA256,
        "ECDHE-ECDSA-CHACHA20-POLY1305",
        &["aECDSA", "ECDSA", "CHACHA20"],
    ),
    (
        suite::TLS_ECDHE_RSA_WITH_CHACHA20_POLY1305_SHA256,
        "ECDHE-RSA-CHACHA20-POLY1305",
        &["aRSA", "CHACHA20"],
    ),
    (
        suite::TLS_ECDHE_ECDSA_WITH_AES_128_GCM_SHA256,
        "ECDHE-ECDSA-AES128-GCM-SHA256",
        &["aECDSA", "ECDSA", "AES", "AES128", "AESGCM", "FIPS"],
    ),
    (
        suite::TLS_ECDHE_RSA_WITH_AES_128_GCM_SHA256,
        "ECDHE-RSA-AES128-GCM-SHA256",
        &["aRSA", "AES", "AES128", "AESGCM", "FIPS"],
    ),
];

const EVERY: [&str; 9] = [
    "ALL", "DEFAULT", "HIGH", "TLSv1.2", "ECDHE", "EECDH", "ECDH", "kECDHE", "kEECDH",
];

/// `None` is a suite that rustls lacks.
static TLS13: [(&str, Option<SupportedCipherSuite>); 5] = [
    (
        "TLS_AES_256_GCM_SHA384",
        Some(suite::TLS13_AES_256_GCM_SHA384),
    ),
    (
        "TLS_AES_128_GCM_SHA256",
        Some(suite::TLS13_AES_128_GCM_SHA256),
    ),
    (
        "TLS_CHACHA20_POLY1305_SHA256",
        Some(suite::TLS13_CHACHA20_POLY1305_SHA256),
    ),
    ("TLS_AES_128_CCM_SHA256", None),
    ("TLS_AES_128_CCM_8_SHA256", None),
];

/// The group of an OpenSSL name; `Some(None)` is one that rustls lacks.
fn group(name: &str) -> Option<Option<&'static dyn SupportedKxGroup>> {
    Some(match name.to_ascii_lowercase().as_str() {
        "x25519" => Some(kx_group::X25519),
        "p-256" | "prime256v1" | "secp256r1" => Some(kx_group::SECP256R1),
        "p-384" | "secp384r1" => Some(kx_group::SECP384R1),
        "p-521" | "secp521r1" | "x448" => None,
        "ffdhe2048" | "ffdhe3072" | "ffdhe4096" | "ffdhe6144" | "ffdhe8192" => None,
        "x25519mlkem768" | "secp256r1mlkem768" | "secp384r1mlkem1024" => None,
        "mlkem512" | "mlkem768" | "mlkem1024" => None,
        old if OLD_GROUPS.contains(&old) => None,
        _ => return None,
    })
}

/// Groups of TLS 1.2 and Brainpool, which rustls lacks.
static OLD_GROUPS: [&str; 41] = [
    "p-192",
    "prime192v1",
    "secp192r1",
    "p-224",
    "secp224r1",
    "secp160k1",
    "secp160r1",
    "secp160r2",
    "secp192k1",
    "secp224k1",
    "secp256k1",
    "brainpoolp256r1",
    "brainpoolp384r1",
    "brainpoolp512r1",
    "brainpoolp256r1tls13",
    "brainpoolp384r1tls13",
    "brainpoolp512r1tls13",
    "b-163",
    "b-233",
    "b-283",
    "b-409",
    "b-571",
    "k-163",
    "k-233",
    "k-283",
    "k-409",
    "k-571",
    "sect163k1",
    "sect163r1",
    "sect163r2",
    "sect193r1",
    "sect193r2",
    "sect233k1",
    "sect233r1",
    "sect239k1",
    "sect283k1",
    "sect283r1",
    "sect409k1",
    "sect409r1",
    "sect571k1",
    "sect571r1",
];

/// The signature algorithms of OpenSSL, by both their names.
static SCHEMES: [(&str, &str, SignatureScheme); 29] = [
    (
        "ecdsa_secp256r1_sha256",
        "ECDSA+SHA256",
        SignatureScheme::ECDSA_NISTP256_SHA256,
    ),
    (
        "ecdsa_secp384r1_sha384",
        "ECDSA+SHA384",
        SignatureScheme::ECDSA_NISTP384_SHA384,
    ),
    (
        "ecdsa_secp521r1_sha512",
        "ECDSA+SHA512",
        SignatureScheme::ECDSA_NISTP521_SHA512,
    ),
    ("ed25519", "", SignatureScheme::ED25519),
    ("ed448", "", SignatureScheme::ED448),
    (
        "rsa_pss_rsae_sha256",
        "RSA-PSS+SHA256",
        SignatureScheme::RSA_PSS_SHA256,
    ),
    (
        "rsa_pss_rsae_sha384",
        "RSA-PSS+SHA384",
        SignatureScheme::RSA_PSS_SHA384,
    ),
    (
        "rsa_pss_rsae_sha512",
        "RSA-PSS+SHA512",
        SignatureScheme::RSA_PSS_SHA512,
    ),
    ("rsa_pss_pss_sha256", "", SignatureScheme::Unknown(0x0809)),
    ("rsa_pss_pss_sha384", "", SignatureScheme::Unknown(0x080a)),
    ("rsa_pss_pss_sha512", "", SignatureScheme::Unknown(0x080b)),
    (
        "rsa_pkcs1_sha256",
        "RSA+SHA256",
        SignatureScheme::RSA_PKCS1_SHA256,
    ),
    (
        "rsa_pkcs1_sha384",
        "RSA+SHA384",
        SignatureScheme::RSA_PKCS1_SHA384,
    ),
    (
        "rsa_pkcs1_sha512",
        "RSA+SHA512",
        SignatureScheme::RSA_PKCS1_SHA512,
    ),
    (
        "rsa_pkcs1_sha224",
        "RSA+SHA224",
        SignatureScheme::Unknown(0x0301),
    ),
    (
        "rsa_pkcs1_sha1",
        "RSA+SHA1",
        SignatureScheme::RSA_PKCS1_SHA1,
    ),
    (
        "ecdsa_sha1",
        "ECDSA+SHA1",
        SignatureScheme::ECDSA_SHA1_Legacy,
    ),
    (
        "ecdsa_sha224",
        "ECDSA+SHA224",
        SignatureScheme::Unknown(0x0303),
    ),
    ("dsa_sha1", "DSA+SHA1", SignatureScheme::Unknown(0x0202)),
    ("dsa_sha224", "DSA+SHA224", SignatureScheme::Unknown(0x0302)),
    ("dsa_sha256", "DSA+SHA256", SignatureScheme::Unknown(0x0402)),
    ("dsa_sha384", "DSA+SHA384", SignatureScheme::Unknown(0x0502)),
    ("dsa_sha512", "DSA+SHA512", SignatureScheme::Unknown(0x0602)),
    (
        "ecdsa_brainpoolP256r1tls13_sha256",
        "ecdsa_brainpoolP256r1_sha256",
        SignatureScheme::Unknown(0x081a),
    ),
    (
        "ecdsa_brainpoolP384r1tls13_sha384",
        "ecdsa_brainpoolP384r1_sha384",
        SignatureScheme::Unknown(0x081b),
    ),
    (
        "ecdsa_brainpoolP512r1tls13_sha512",
        "ecdsa_brainpoolP512r1_sha512",
        SignatureScheme::Unknown(0x081c),
    ),
    ("mldsa44", "", SignatureScheme::Unknown(0x0904)),
    ("mldsa65", "", SignatureScheme::Unknown(0x0905)),
    ("mldsa87", "", SignatureScheme::Unknown(0x0906)),
];

/// The provider of a server with `options`; takes from `versions` those that
/// its ciphers leave out.
pub(super) fn provider(
    options: &ServerOptions,
    versions: &mut Vec<&'static SupportedProtocolVersion>,
) -> Result<CryptoProvider, OptionError> {
    let mut provider = rustls::crypto::ring::default_provider();
    if let Some(list) = given(&options.ciphers) {
        // Node takes the list apart in the same way.
        let (new, old): (Vec<_>, Vec<_>) = list
            .split(':')
            .filter(|name| !name.is_empty())
            .partition(|name| name.starts_with("TLS_"));
        let mut suites = tls13_suites(&new)?;
        if old.is_empty() {
            versions.retain(|version| **version != rustls::version::TLS12);
        } else if versions.contains(&&rustls::version::TLS12) {
            let old = tls12_suites(&old.join(":"));
            if old.is_empty() {
                return Err(no_cipher_match());
            }
            suites.extend(old);
        }
        provider.cipher_suites = suites;
    }
    if let Some(list) = options.curves.as_deref().filter(|list| *list != "auto") {
        provider.kx_groups = groups(list)?;
    }
    Ok(provider)
}

fn given(option: &Option<String>) -> Option<&str> {
    option.as_deref().filter(|list| !list.is_empty())
}

fn no_cipher_match() -> OptionError {
    (
        "ERR_SSL_NO_CIPHER_MATCH",
        "error:0A0000B9:SSL routines::no cipher match".into(),
    )
}

/// Without a name of TLS 1.3, all of its suites stay.
fn tls13_suites(names: &[&str]) -> Result<Vec<SupportedCipherSuite>, OptionError> {
    if names.is_empty() {
        return Ok(TLS13.iter().filter_map(|(_, suite)| *suite).collect());
    }
    let mut suites: Vec<SupportedCipherSuite> = Vec::new();
    for name in names {
        let known = TLS13.iter().find(|(it, _)| it == name);
        suites.extend(known.ok_or_else(no_cipher_match)?.1);
    }
    if suites.is_empty() {
        return Err(no_cipher_match());
    }
    Ok(suites)
}

/// OpenSSL's cipher string over the suites above. Their order does not count:
/// rustls follows the client's.
fn tls12_suites(list: &str) -> Vec<SupportedCipherSuite> {
    #[derive(Clone, Copy, PartialEq)]
    enum State {
        Off,
        On,
        /// By `!`: nothing brings it back.
        Dead,
    }
    let mut states = [State::Off; 6];
    for item in list.split([':', ',', ';', ' ']) {
        // `@STRENGTH` sorts, and every suite meets every `@SECLEVEL` but 5.
        let item = item.split('@').next().unwrap_or_default();
        let (to, item) = match item.as_bytes().first() {
            // `+` only moves to the end.
            None | Some(b'+') => continue,
            Some(b'!') => (State::Dead, &item[1..]),
            Some(b'-') => (State::Off, &item[1..]),
            _ => (State::On, item),
        };
        for ((_, name, keywords), state) in TLS12.iter().zip(&mut states) {
            let all = item
                .split('+')
                .all(|it| it == *name || keywords.contains(&it) || EVERY.contains(&it));
            if all && *state != State::Dead {
                *state = to;
            }
        }
    }
    let on = TLS12.iter().zip(states).filter(|it| it.1 == State::On);
    on.map(|((suite, ..), _)| *suite).collect()
}

fn groups(list: &str) -> Result<Vec<&'static dyn SupportedKxGroup>, OptionError> {
    let mut groups: Vec<&'static dyn SupportedKxGroup> = Vec::new();
    for item in list.split([':', '/']).filter(|item| !item.is_empty()) {
        if item.eq_ignore_ascii_case("DEFAULT") {
            groups.extend([kx_group::X25519, kx_group::SECP256R1, kx_group::SECP384R1]);
            continue;
        }
        // `*` marks a key share to expect, `?` a name to skip if unknown, and
        // `-` takes a group out again.
        let name = item.trim_start_matches(['*', '?', '-']);
        match group(name) {
            Some(Some(group)) if item[..item.len() - name.len()].contains('-') => {
                groups.retain(|it| it.name() != group.name())
            }
            Some(group) => groups.extend(group),
            None if item.contains('?') => {}
            None => {
                return Err((
                    "ERR_CRYPTO_OPERATION_FAILED",
                    "Failed to set ECDH curve".into(),
                ))
            }
        }
    }
    if groups.is_empty() {
        return Err((
            "ERR_FEATURE_UNAVAILABLE_ON_PLATFORM",
            format!("Perry serves X25519, P-256 and P-384, and \"ecdhCurve\" allows none of them: {list}"),
        ));
    }
    Ok(groups)
}

/// The schemes of `sigalgs`; `None` allows all.
pub(super) fn schemes(
    options: &ServerOptions,
) -> Result<Option<Arc<[SignatureScheme]>>, OptionError> {
    let Some(list) = given(&options.sigalgs) else {
        return Ok(None);
    };
    let mut schemes = Vec::new();
    for item in list.split(':') {
        let name = item.trim_start_matches('?');
        if name.is_empty() {
            continue;
        }
        // OpenSSL has two words for the same padding.
        let long = name.get(..4).filter(|it| it.eq_ignore_ascii_case("PSS+"));
        let long = long.map(|_| format!("RSA-{name}"));
        let name = long.as_deref().unwrap_or(name);
        let known = SCHEMES
            .iter()
            .find(|(new, old, _)| new.eq_ignore_ascii_case(name) || old.eq_ignore_ascii_case(name));
        match known {
            Some((.., scheme)) => schemes.push(*scheme),
            None if item.starts_with('?') => {}
            None => return Err(("", "Failed to set sigalgs".into())),
        }
    }
    Ok(Some(schemes.into()))
}

/// A key that signs only with the schemes of `sigalgs`.
#[derive(Debug)]
pub(super) struct RestrictedKey {
    pub(super) key: Arc<dyn SigningKey>,
    pub(super) schemes: Arc<[SignatureScheme]>,
}

impl SigningKey for RestrictedKey {
    fn choose_scheme(&self, offered: &[SignatureScheme]) -> Option<Box<dyn Signer>> {
        let mut offered = offered.to_vec();
        offered.retain(|scheme| self.schemes.contains(scheme));
        self.key.choose_scheme(&offered)
    }

    fn public_key(&self) -> Option<SubjectPublicKeyInfoDer<'_>> {
        self.key.public_key()
    }

    fn algorithm(&self) -> SignatureAlgorithm {
        self.key.algorithm()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(list: &str) -> Vec<&'static str> {
        let suites = tls12_suites(list);
        let named = |suite: SupportedCipherSuite| TLS12.iter().find(|it| it.0 == suite).unwrap().1;
        suites.into_iter().map(named).collect()
    }

    fn with(ciphers: &str, mask: i32) -> Result<(usize, usize), OptionError> {
        let options = ServerOptions {
            ciphers: Some(ciphers.into()),
            ..ServerOptions::default()
        };
        let mut versions = crate::tls::protocol_versions(mask);
        let suites = provider(&options, &mut versions)?.cipher_suites.len();
        Ok((suites, versions.len()))
    }

    #[test]
    fn a_cipher_string_selects_as_in_openssl() {
        assert_eq!(names("HIGH:!aNULL:!MD5").len(), 6);
        for all in [
            "DEFAULT@SECLEVEL=0",
            "DEFAULT:@SECLEVEL=1",
            "ALL@SECLEVEL=0",
            "HIGH:!aNULL@SECLEVEL=1",
            "DEFAULT@STRENGTH@SECLEVEL=0",
        ] {
            assert_eq!(names(all).len(), 6, "{all}");
        }
        let one = "ECDHE-RSA-AES128-GCM-SHA256";
        assert_eq!(names(&format!("{one}@SECLEVEL=0")), [one]);
        assert_eq!(names("AES256-SHA:RSA:FOO").len(), 0);
        assert_eq!(names("ECDHE+aRSA+AES256"), ["ECDHE-RSA-AES256-GCM-SHA384"]);
        let chacha = [
            "ECDHE-ECDSA-CHACHA20-POLY1305",
            "ECDHE-RSA-CHACHA20-POLY1305",
        ];
        assert_eq!(names("ALL:!AES"), chacha);
        assert_eq!(names("ALL:!AES:AES"), chacha, "`!` is final");
        assert_eq!(names("CHACHA20:AES:-AES"), chacha);
        assert_eq!(names("ALL:-AES:AES").len(), 6);
    }

    #[test]
    fn a_list_for_one_version_leaves_the_other_as_node_does() {
        let gcm = "ECDHE-RSA-AES256-GCM-SHA384";
        assert_eq!(with("", 0), Ok((9, 2)));
        assert_eq!(with(gcm, 0), Ok((4, 2)), "all of TLS 1.3 stay");
        assert_eq!(with("TLS_AES_256_GCM_SHA384", 0), Ok((1, 1)));
        assert_eq!(with("TLS_AES_256_GCM_SHA384", 1), Ok((1, 0)));
        assert_eq!(with("AES256-SHA", 2), Ok((3, 1)), "TLS 1.2 is off");
        for bad in [
            "AES256-SHA",
            "@SECLEVEL=0",
            "TLS_FOO",
            "TLS_AES_128_CCM_SHA256",
            "TLS_AES_256_GCM_SHA384@SECLEVEL=0",
        ] {
            assert_eq!(with(bad, 0).unwrap_err().0, "ERR_SSL_NO_CIPHER_MATCH");
        }
    }

    #[test]
    fn a_group_that_rustls_lacks_is_left_out_and_an_unknown_one_throws() {
        let named = |list| groups(list).map(|it| it.iter().map(|it| it.name()).collect::<Vec<_>>());
        let p384 = rustls::NamedGroup::secp384r1;
        let x25519 = rustls::NamedGroup::X25519;
        assert_eq!(named("P-521:secp384r1").unwrap(), [p384]);
        assert_eq!(named("*x25519/?nope:P-384").unwrap(), [x25519, p384]);
        let p256 = rustls::NamedGroup::secp256r1;
        for old in [
            "brainpoolP256r1",
            "brainpoolP384r1",
            "secp256k1",
            "secp224r1",
        ] {
            assert_eq!(named(&format!("{old}:P-256")).unwrap(), [p256], "{old}");
        }
        assert_eq!(named("DEFAULT").unwrap(), [x25519, p256, p384]);
        assert_eq!(named("DEFAULT:-X25519:-?nope").unwrap(), [p256, p384]);
        assert_eq!(named("P-384:DEFAULT:-P-384").unwrap(), [x25519, p256]);
        assert_eq!(
            named("nope:X25519").unwrap_err().0,
            "ERR_CRYPTO_OPERATION_FAILED"
        );
        let none = named("P-521").unwrap_err();
        assert_eq!(none.0, "ERR_FEATURE_UNAVAILABLE_ON_PLATFORM");
    }

    #[test]
    fn sigalgs_has_the_names_of_openssl() {
        let read = |list: &str| {
            let sigalgs = Some(list.to_owned());
            schemes(&ServerOptions {
                sigalgs,
                ..ServerOptions::default()
            })
        };
        let two = [SignatureScheme::RSA_PSS_SHA256, SignatureScheme::ED25519];
        assert_eq!(
            read("PSS+SHA256:ed25519").unwrap().as_deref(),
            Some(&two[..])
        );
        assert_eq!(
            read("rsa_pss_rsae_sha256:?nope:?:ED25519")
                .unwrap()
                .as_deref(),
            Some(&two[..])
        );
        // Known, and not for a server of rustls.
        for more in ["ECDSA+SHA224", "DSA+SHA256", "mldsa65"] {
            let schemes = read(&format!("ed25519:{more}")).unwrap().unwrap();
            assert_eq!(schemes[0], SignatureScheme::ED25519);
            assert!(matches!(schemes[1], SignatureScheme::Unknown(_)), "{more}");
        }
        assert!(read("rsa_pss_rsae_sha256:nope").is_err());
    }
}
