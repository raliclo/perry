//! The socket tests assert process-wide descriptor counts and socket-cell
//! reuse, so two of them running at once in one test binary make each other
//! fail (#12304). Every test that opens a socket, enters a worker agent or
//! counts `/proc/self/fd` must hold `crate::test_serial()`, directly or through
//! a helper defined in the same file.

const SOURCES: &[(&str, &str)] = &[
    ("lib.rs", include_str!("lib.rs")),
    ("jsvalue.rs", include_str!("jsvalue.rs")),
    ("native_dispatch.rs", include_str!("native_dispatch.rs")),
    ("payload_io.rs", include_str!("payload_io.rs")),
    ("payload_lookup.rs", include_str!("payload_lookup.rs")),
    (
        "payload_regression_tests.rs",
        include_str!("payload_regression_tests.rs"),
    ),
    ("payload_tests.rs", include_str!("payload_tests.rs")),
    (
        "tls/rejection_tests.rs",
        include_str!("tls/rejection_tests.rs"),
    ),
    ("turnloop_tls.rs", include_str!("turnloop_tls.rs")),
];

const SHARED_STATE: &[&str] = &[
    "TcpListener",
    "TcpStream",
    "UnixStream",
    "/proc/self/fd",
    "enter_worker_agent",
    "new_socket",
];

const LOCK: &str = "test_serial()";
const TEST_ATTR: &str = "#[test]";

fn fn_text<'a>(src: &'a str, name: &str) -> &'a str {
    let Some(start) = src.find(&format!("fn {name}(")) else {
        return "";
    };
    let rest = &src[start + 1..];
    let end = [rest.find("\nfn "), rest.find(TEST_ATTR)]
        .into_iter()
        .flatten()
        .min()
        .unwrap_or(rest.len());
    &src[start..start + 1 + end]
}

fn called_names(body: &str) -> Vec<&str> {
    let mut names = Vec::new();
    let bytes = body.as_bytes();
    for (open, _) in body.match_indices('(') {
        let mut start = open;
        while start > 0 && (bytes[start - 1].is_ascii_alphanumeric() || bytes[start - 1] == b'_') {
            start -= 1;
        }
        if start < open {
            names.push(&body[start..open]);
        }
    }
    names
}

fn unserialized(file: &str, src: &str) -> Vec<String> {
    let mut missing = Vec::new();
    for segment in src.split(TEST_ATTR).skip(1) {
        let Some(at) = segment.find("fn ") else {
            continue;
        };
        let name_end = segment[at + 3..]
            .find('(')
            .map_or(segment.len(), |i| at + 3 + i);
        let name = &segment[at + 3..name_end];
        let body = segment[name_end..]
            .find("\nfn ")
            .map_or(segment, |i| &segment[..name_end + i]);
        if !SHARED_STATE.iter().any(|marker| body.contains(marker)) || body.contains(LOCK) {
            continue;
        }
        let via_helper = called_names(body)
            .into_iter()
            .filter(|callee| *callee != name)
            .any(|callee| fn_text(src, callee).contains(LOCK));
        if !via_helper {
            missing.push(format!("{file}::{name}"));
        }
    }
    missing
}

#[test]
fn every_shared_state_test_holds_the_serial_lock() {
    let missing: Vec<String> = SOURCES
        .iter()
        .flat_map(|(file, src)| unserialized(file, src))
        .collect();
    assert!(
        missing.is_empty(),
        "tests touching sockets or descriptor counts without crate::test_serial(): {missing:?}"
    );
}

#[test]
fn the_check_sees_the_tests_it_guards() {
    let guarded = SOURCES
        .iter()
        .filter(|(_, src)| SHARED_STATE.iter().any(|marker| src.contains(marker)))
        .count();
    assert!(
        guarded >= 2,
        "the scanned sources no longer contain socket tests"
    );
    let probe =
        "#[test]\nfn probe() {\n    let l = std::net::TcpListener::bind(\"127.0.0.1:0\");\n}\n";
    assert_eq!(
        unserialized("probe.rs", probe),
        vec!["probe.rs::probe".to_string()]
    );
}

#[test]
fn the_124k_socket_churn_is_ignored_in_debug_builds() {
    let src = include_str!("payload_tests.rs");
    let at = src
        .find("fn n3_fifty_thousand_sequential_and_fifty_thousand_concurrent_sockets_release_everything")
        .expect("n3 is still defined");
    let attrs = &src[src[..at].rfind("\n\n").unwrap_or(0)..at];
    assert!(
        attrs.contains("cfg_attr(debug_assertions, ignore"),
        "n3 runs 124k loopback sockets and must be skipped by a debug cargo test"
    );
}
