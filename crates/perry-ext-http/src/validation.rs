//! Node-compatible argument validation for `http.request` / `http.get`
//! (and the `https` twins). Node throws on bad method / path / headers /
//! protocol / URL / option types *before* a connection is attempted; Perry
//! previously accepted the bad input silently, so the corpus'
//! `assert.throws(...)` cases failed with "Missing expected exception"
//! (#4907).
//!
//! Each helper either returns normally or `js_throw`s a `TypeError` carrying
//! the matching `ERR_*` code (the same mechanism `agent.rs` uses for
//! `ERR_OUT_OF_RANGE`). Throwing unwinds through the codegen call site back
//! to the JS `try` / `assert.throws` frame.

use crate::request_headers::header_value_string;
use crate::server::response::header_values::header_value_bytes_valid;
use perry_ffi::{throw_with_code, ErrorKind};

/// Node HTTP token bytes (RFC 7230 `tchar`, mirrored from
/// `lib/_http_common.js` `tokenRegExp`). Used for both method names and
/// header field names.
fn is_token_byte(b: u8) -> bool {
    matches!(b,
        b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9'
        | b'!' | b'#' | b'$' | b'%' | b'&' | b'\'' | b'*'
        | b'+' | b'-' | b'.' | b'^' | b'_' | b'`' | b'|' | b'~')
}

pub(crate) fn is_valid_token(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(is_token_byte)
}

/// `http.request` / `get` with a string argument treats it as a WHATWG URL:
/// `url = urlToHttpOptions(new URL(input))`. A bare hostname
/// (`'www.nodejs.org'`), a scheme-less address (`'127.0.0.1'`), or a
/// host-less URL (`'http://:80/'`) all make `new URL(...)` throw
/// `TypeError [ERR_INVALID_URL]`. Mirror that here, before Perry's lenient
/// `"{proto}://{raw}"` prepend (#769) would otherwise paper over it.
pub(crate) fn validate_client_url_string(raw: &str) {
    let invalid = match url::Url::parse(raw) {
        Ok(u) => u.host_str().map(|h| h.is_empty()).unwrap_or(true),
        Err(_) => true,
    };
    if invalid {
        throw_with_code("Invalid URL", "ERR_INVALID_URL", ErrorKind::TypeError);
    }
}

/// Validate the options bag shared by `http.request` / `http.get` /
/// `new ClientRequest(...)`. `request_agent::check_protocol` checks the
/// protocol, which depends on the agent and the URL.
pub(crate) fn validate_client_options(opts: &serde_json::Value) {
    let obj = match opts.as_object() {
        Some(o) => o,
        None => return,
    };

    // `insecureHTTPParser` must be a boolean when present (Node:
    // `validateBoolean(insecureHTTPParser, 'options.insecureHTTPParser')`).
    if let Some(v) = obj.get("insecureHTTPParser") {
        if !v.is_boolean() && !v.is_null() {
            throw_with_code(
                "The \"options.insecureHTTPParser\" property must be of type boolean.",
                "ERR_INVALID_ARG_TYPE",
                ErrorKind::TypeError,
            );
        }
    }

    // `timeout`, when present, must be a number (Node:
    // `validateNumber(timeout, 'timeout')`). `timeout: null` throws.
    if let Some(v) = obj.get("timeout") {
        if !v.is_number() {
            throw_with_code(
                "The \"timeout\" argument must be of type number.",
                "ERR_INVALID_ARG_TYPE",
                ErrorKind::TypeError,
            );
        }
    }

    // `method`, when a *non-empty* string, must be a valid HTTP token. The
    // error message quotes the *raw* (non-upper-cased) method, matching
    // `validateHttpToken(method, 'Method')`. Node only validates a truthy
    // method (`if (methodIsString && method)` in lib/_http_client.js); a
    // falsy one (`''`, `undefined`, `null`) falls through to the `'GET'`
    // default instead of throwing (#4970).
    if let Some(method) = obj.get("method").and_then(|v| v.as_str()) {
        if !method.is_empty() && !is_valid_token(method) {
            throw_with_code(
                &format!("Method must be a valid HTTP token [\"{method}\"]"),
                "ERR_INVALID_HTTP_TOKEN",
                ErrorKind::TypeError,
            );
        }
    }

    // `path` must not contain unescaped characters: Node rejects anything
    // outside `!-ÿ` (`INVALID_PATH_REGEX`).
    if let Some(path) = obj.get("path").and_then(|v| v.as_str()) {
        if path.chars().any(|c| {
            let cp = c as u32;
            !(0x21..=0xff).contains(&cp)
        }) {
            throw_with_code(
                "Request path contains unescaped characters",
                "ERR_UNESCAPED_CHARACTERS",
                ErrorKind::TypeError,
            );
        }
    }

    // Header field names must be valid HTTP tokens, and the `Host` header may
    // not be an array (Node computes a single Host line from it).
    if let Some(headers) = obj.get("headers").and_then(|v| v.as_object()) {
        for (name, value) in headers {
            if name.eq_ignore_ascii_case("host") && value.is_array() {
                throw_with_code(
                    "The \"options.headers.host\" property must be of type string.",
                    "ERR_INVALID_ARG_TYPE",
                    ErrorKind::TypeError,
                );
            }
            if !is_valid_token(name) {
                throw_with_code(
                    &format!("Header name must be a valid HTTP token [\"{name}\"]"),
                    "ERR_INVALID_HTTP_TOKEN",
                    ErrorKind::TypeError,
                );
            }
        }
    }
}

/// What Node's `setHeader` refuses in a name and its value's text.
#[derive(Debug, PartialEq)]
enum HeaderFault {
    Name,
    Value,
}

fn header_fault(name: &str, value: &str) -> Option<HeaderFault> {
    if !is_valid_token(name) {
        Some(HeaderFault::Name)
    } else if !header_value_bytes_valid(value.as_bytes()) {
        Some(HeaderFault::Value)
    } else {
        None
    }
}

/// Throw for a header that would change the message it is written into.
pub(crate) fn validate_header(name: &str, value: &str) {
    match header_fault(name, value) {
        None => {}
        Some(HeaderFault::Name) => throw_with_code(
            &format!("Header name must be a valid HTTP token [\"{name}\"]"),
            "ERR_INVALID_HTTP_TOKEN",
            ErrorKind::TypeError,
        ),
        Some(HeaderFault::Value) => throw_with_code(
            &format!("Invalid character in header content [\"{name}\"]"),
            "ERR_INVALID_CHAR",
            ErrorKind::TypeError,
        ),
    }
}

/// The `headers` option as `headers_from_options` reads it, in its own order.
fn option_headers(opts: &serde_json::Value) -> Vec<(&str, String)> {
    match opts.get("headers") {
        Some(serde_json::Value::Object(headers)) => headers
            .iter()
            .map(|(name, value)| (name.as_str(), header_value_string(name, value)))
            .collect(),
        Some(serde_json::Value::Array(pairs)) => pairs
            .iter()
            .filter_map(|pair| {
                let name = pair.get(0)?.as_str()?;
                Some((name, header_value_string(name, pair.get(1)?)))
            })
            .collect(),
        _ => Vec::new(),
    }
}

/// Node checks the headers last, once the agent and the target are known.
pub(crate) fn validate_client_headers(opts: &serde_json::Value) {
    for (name, value) in option_headers(opts) {
        validate_header(name, &value);
    }
}

/// The host a request puts into its Host header by itself: the one already in
/// `headers`, or `target`, the `host` option. Node makes none for headers in an
/// array or with `setHost: false`, and a CONNECT's names its authority.
pub(crate) fn generated_host<'a>(
    headers: &'a std::collections::HashMap<String, String>,
    opts: &serde_json::Value,
    method: &str,
    target: &'a str,
) -> Option<&'a str> {
    if let Some((_, host)) = headers
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case("host"))
    {
        return Some(host);
    }
    let unset = opts.get("headers").is_some_and(|h| h.is_array())
        || opts.get("setHost") == Some(&serde_json::Value::Bool(false));
    (method != "CONNECT" && !unset).then_some(target)
}

#[cfg(test)]
mod header_tests {
    use super::*;

    #[test]
    fn the_generated_host_header_is_the_one_checked() {
        let none = std::collections::HashMap::new();
        let made = std::collections::HashMap::from([("host".to_string(), "made".to_string())]);
        for (headers, opts, method, host) in [
            (&none, r#"{}"#, "GET", Some("h")),
            (&made, r#"{}"#, "GET", Some("made")),
            (&made, r#"{"setHost":false}"#, "GET", Some("made")),
            (&none, r#"{"setHost":false}"#, "GET", None),
            (&none, r#"{"headers":[["X-A","a"]]}"#, "GET", None),
            (&none, r#"{}"#, "CONNECT", None),
        ] {
            let opts = serde_json::from_str(opts).unwrap();
            assert_eq!(generated_host(headers, &opts, method, "h"), host, "{opts}");
        }
    }

    #[test]
    fn header_options_are_checked_by_name_and_text() {
        let first = |opts: &str| {
            option_headers(&serde_json::from_str(opts).unwrap())
                .iter()
                .find_map(|(name, value)| header_fault(name, value))
        };
        for (opts, fault) in [
            (r#"{}"#, None),
            (
                r#"{"headers":{"X-A":"a\tb","X-B":"caf\u00e9","X-C":5,"X-D":""}}"#,
                None,
            ),
            (r#"{"headers":[["X-A","a"],["X-B",["a","b"]]]}"#, None),
            (r#"{"headers":{"X A":"a"}}"#, Some(HeaderFault::Name)),
            (r#"{"headers":[["X\r\nA","a"]]}"#, Some(HeaderFault::Name)),
            (
                r#"{"headers":{"X-A":"a\r\nX-B: 1"}}"#,
                Some(HeaderFault::Value),
            ),
            (r#"{"headers":{"Host":"a\nb"}}"#, Some(HeaderFault::Value)),
            (r#"{"headers":{"X-A":"\u0100"}}"#, Some(HeaderFault::Value)),
            (
                r#"{"headers":{"Cookie":["a=1","b=2\r"]}}"#,
                Some(HeaderFault::Value),
            ),
            (
                r#"{"headers":[["X-A",["a","b\u0000"]]]}"#,
                Some(HeaderFault::Value),
            ),
        ] {
            assert_eq!(first(opts), fault, "{opts}");
        }
    }
}
