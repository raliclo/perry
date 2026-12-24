//! The framing contract after moving transport ownership to Socket. These
//! witnesses exercise fragmented input, retries and terminal effects directly.
use super::*;
use std::collections::HashMap;

fn request(mode: Mode) -> Outbound {
    Outbound {
        request_handle: 123,
        method: "GET".into(),
        url: url::Url::parse("http://127.0.0.1:9/path").unwrap(),
        target: None,
        headers: HashMap::new(),
        body: Vec::new(),
        body_state: Body::Whole,
        timeout_ms: None,
        mode,
        reuse: false,
        program: false,
        key: PoolKey {
            agent: 7,
            https: false,
            host: "127.0.0.1".into(),
            port: 9,
            proxy: None,
            tls: 0,
        },
        tls: None,
        proxy: None,
        tunnel: None,
        extra: Vec::new(),
        _request_lease: None,
    }
}
fn writes(effects: &[Effect]) -> Vec<u8> {
    effects
        .iter()
        .filter_map(|effect| match effect {
            Effect::Write(bytes) => Some(bytes.as_slice()),
            _ => None,
        })
        .flatten()
        .copied()
        .collect()
}
fn kinds(effects: &[Effect]) -> Vec<&'static str> {
    effects
        .iter()
        .filter_map(|effect| match effect {
            Effect::Push(PendingHttpEvent::ResponseHead { .. }) => Some("head"),
            Effect::Push(PendingHttpEvent::ResponseChunk { .. }) => Some("chunk"),
            Effect::Push(PendingHttpEvent::ResponseEnd { .. }) => Some("end"),
            Effect::Push(PendingHttpEvent::Response { .. }) => Some("response"),
            Effect::Push(PendingHttpEvent::Continue { .. }) => Some("continue"),
            Effect::Push(PendingHttpEvent::Timeout { .. }) => Some("timeout"),
            Effect::Push(PendingHttpEvent::UploadSettled { .. }) => Some("settled"),
            Effect::Park => Some("park"),
            Effect::RetireRequest(_) => Some("retire"),
            Effect::Close => Some("close"),
            _ => None,
        })
        .collect()
}
fn connected(out: Outbound) -> Conn {
    let mut conn = Conn::new(out, false);
    let sent = on_connect(&mut conn);
    assert!(writes(&sent).starts_with(b"GET /path HTTP/1.1\r\n"));
    conn
}
#[test]
fn fragmented_headers_stream_one_head_then_body_and_retire_once() {
    let mut conn = connected(request(Mode::Normal));
    assert!(on_data(&mut conn, b"HTTP/1.1 200 Fine By Me\r\ncontent-le").is_empty());
    let effects = on_data(&mut conn, b"ngth: 2\r\n\r\nok");
    assert_eq!(kinds(&effects), ["head", "chunk", "retire", "end", "close"]);
    assert!(effects.iter().any(|effect| matches!(effect,
        Effect::Push(PendingHttpEvent::ResponseHead { status_message, .. }) if status_message == "Fine By Me")));
    assert!(conn.request().is_none());
    assert!(on_closed(&mut conn).is_empty());
}
#[test]
fn chunked_trailers_are_buffered_and_delivered_together() {
    let mut conn = connected(request(Mode::Trailers));
    let effects = on_data(
        &mut conn,
        b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n2\r\nok\r\n0\r\nX-End: yes\r\n\r\n",
    );
    assert_eq!(kinds(&effects), ["retire", "response", "close"]);
    assert!(effects.iter().any(|effect| matches!(effect,
        Effect::Push(PendingHttpEvent::Response { body, trailers, .. })
            if body == b"ok" && trailers == &[("x-end".into(), "yes".into())])));
}
#[test]
fn upgrade_returns_binary_head_once_and_tls_remains_outside_the_parser() {
    let mut out = request(Mode::Upgrade);
    out.key.https = true;
    // A user-supplied TLS socket already owns its session.
    let mut conn = Conn::new(out, true);
    on_connect(&mut conn);
    let effects = on_data(&mut conn,
        b"HTTP/1.1 101 Switching Protocols\r\nConnection: Upgrade\r\nUpgrade: raw\r\n\r\n\0HEAD\xff");
    assert!(effects.iter().any(|effect| matches!(effect,
        Effect::Upgrade { request: 123, status: 101, head, .. } if head == b"\0HEAD\xff")));
    assert!(!effects
        .iter()
        .any(|effect| matches!(effect, Effect::Push(PendingHttpEvent::ResponseHead { .. }))));
    assert!(!effects.iter().any(|effect| matches!(effect, Effect::Close)));
    assert!(conn.request().is_none());
    assert!(on_closed(&mut conn).is_empty());
}
#[test]
fn any_answer_to_a_connect_hands_the_socket_over_with_what_follows_the_head() {
    for (answer, code, rest) in [
        (&b"HTTP/1.1 200 OK\r\n\r\nfirst"[..], 200, &b"first"[..]),
        (
            b"HTTP/1.1 200 OK\r\nContent-Length: 1\r\n\r\nabc",
            200,
            b"abc",
        ),
        (
            b"HTTP/1.0 407 No\r\nContent-Length: 4\r\n\r\nnope",
            407,
            b"nope",
        ),
        (b"HTTP/1.1 502 Bad Gateway\r\n\r\n", 502, b""),
    ] {
        let mut out = request(Mode::Normal);
        out.method = "CONNECT".into();
        out.target = Some("a.test:443".into());
        let mut conn = Conn::new(out, false);
        let sent = on_connect(&mut conn);
        assert!(writes(&sent).starts_with(b"CONNECT a.test:443 HTTP/1.1\r\n"));
        let effects = on_data(&mut conn, answer);
        assert!(
            effects.iter().any(|effect| matches!(effect,
            Effect::Upgrade { request: 123, status, head, .. } if *status == code && head == rest))
        );
        assert_eq!(kinds(&effects), ["retire"]);
        assert!(!conn.reusable());
        assert!(on_closed(&mut conn).is_empty());
    }
}
#[test]
fn continue_waits_for_interim_then_sends_the_supplied_body() {
    let mut out = request(Mode::Continue);
    out.body = b"held".to_vec();
    let mut conn = Conn::new(out, false);
    let initial = on_connect(&mut conn);
    assert!(!writes(&initial).ends_with(b"held"));
    let mut supplied = Vec::new();
    continue_body(&mut conn, 123, b"held".to_vec(), &mut supplied);
    assert!(supplied.is_empty());
    let interim = on_data(&mut conn, b"HTTP/1.1 100 Continue\r\n\r\n");
    assert_eq!(kinds(&interim), ["continue"]);
    assert_eq!(writes(&interim), b"4\r\nheld\r\n0\r\n\r\n");
    let end = on_data(&mut conn, b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n");
    assert_eq!(kinds(&end), ["head", "retire", "end", "close"]);
}
#[test]
fn close_delimited_body_finishes_on_eof() {
    let mut conn = connected(request(Mode::Normal));
    let first = on_data(&mut conn, b"HTTP/1.0 200 OK\r\n\r\nbody");
    assert_eq!(kinds(&first), ["head", "chunk"]);
    let end = on_eof(&mut conn);
    assert_eq!(kinds(&end), ["retire", "end", "close"]);
    assert!(on_closed(&mut conn).is_empty());
}
#[test]
fn a_reused_socket_without_response_bytes_hangs_up() {
    let mut out = request(Mode::Normal);
    out.reuse = true;
    let mut conn = connected(out);
    let effects = on_data(&mut conn, b"HTTP/1.1 200 OK\r\nContent-Length: 1\r\n\r\na");
    assert!(effects.iter().any(|effect| matches!(effect, Effect::Park)));
    assert!(conn.reusable());
    let effects = conn.restart(request(Mode::Normal));
    assert!(!writes(&effects).is_empty());
    let effects = on_eof(&mut conn);
    assert!(effects.iter().any(|effect| matches!(effect,
        Effect::Push(PendingHttpEvent::CodedError { code, .. }) if code == "ECONNRESET")));
}
#[test]
fn deadline_retires_the_request_and_discards_later_response_bytes() {
    let mut conn = connected(request(Mode::Normal));
    let effects = on_timer(&mut conn);
    assert_eq!(kinds(&effects), ["retire", "timeout", "close"]);
    assert!(on_data(&mut conn, b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n").is_empty());
    assert!(on_closed(&mut conn).is_empty());
}
#[test]
fn connect_error_preserves_node_peer_and_transport_fields() {
    let mut conn = Conn::new(request(Mode::Normal), false);
    let effects = on_error(&mut conn, "ECONNREFUSED", "connect", -111);
    assert!(effects.iter().any(|effect| matches!(effect,
        Effect::Push(PendingHttpEvent::TransportError { message, code, syscall, errno, .. })
        if message == "connect ECONNREFUSED 127.0.0.1:9" && code == "ECONNREFUSED" && syscall == "connect" && *errno == -111)));
    assert!(conn.request().is_none());
}

#[test]
fn a_cancelled_request_is_closed_without_a_late_event() {
    let mut conn = connected(request(Mode::Normal));
    let fx = cancel(&mut conn, 123);
    assert!(fx.iter().any(|e| matches!(e, Effect::Close)));
    assert!(fx.iter().any(|e| matches!(e, Effect::RetireRequest(123))));
    assert!(!fx.iter().any(|e| matches!(e, Effect::Push(_))));
    assert!(on_closed(&mut conn).is_empty());
}
#[test]
fn a_response_that_closes_is_never_pooled() {
    let mut out = request(Mode::Normal);
    out.reuse = true;
    let mut conn = connected(out);
    let fx = on_data(
        &mut conn,
        b"HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Length: 1\r\n\r\na",
    );
    assert!(fx.iter().any(|e| matches!(e, Effect::Close)));
    assert!(!fx.iter().any(|e| matches!(e, Effect::Park)));
    assert!(!conn.reusable());
}
#[test]
fn a_close_before_the_head_is_a_socket_hang_up() {
    let mut conn = connected(request(Mode::Normal));
    let fx = on_eof(&mut conn);
    assert!(fx.iter().any(|e| matches!(e, Effect::Push(PendingHttpEvent::CodedError { message, code, .. }) if message == "socket hang up" && code == "ECONNRESET")));
    assert!(on_closed(&mut conn).is_empty());
}

/// A request whose body starts with `body` and goes on.
fn open_request(body: &[u8]) -> Outbound {
    let mut out = request(Mode::Normal);
    out.body = body.to_vec();
    out.body_state = Body::Open;
    out.reuse = true;
    out
}
const ANSWER: &[u8] = b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n";

#[test]
fn an_open_body_follows_its_chunked_head_part_by_part() {
    let mut conn = Conn::new(open_request(b"ab"), false);
    // Written before the connection is up: it goes out with the head.
    assert!(upload(&mut conn, 123, b"c".to_vec(), false).is_empty());
    assert_eq!(conn.upload_sent(123), Some(false));
    let sent = writes(&on_connect(&mut conn));
    let text = String::from_utf8(sent).unwrap();
    assert!(text.contains("Transfer-Encoding: chunked\r\n"), "{text}");
    assert!(!text.contains("Content-Length"), "{text}");
    assert!(text.ends_with("\r\n\r\n3\r\nabc\r\n"), "{text}");
    assert_eq!(conn.upload_sent(123), Some(true));
    let part = upload(&mut conn, 123, b"de".to_vec(), false);
    assert_eq!(writes(&part), b"2\r\nde\r\n");
    assert!(upload(&mut conn, 9, b"another request".to_vec(), false).is_empty());
    let last = upload(&mut conn, 123, b"f".to_vec(), true);
    assert_eq!(writes(&last), b"1\r\nf\r\n0\r\n\r\n");
    assert!(upload(&mut conn, 123, b"after the end".to_vec(), false).is_empty());
    assert_eq!(
        kinds(&on_data(&mut conn, ANSWER)),
        ["head", "retire", "end", "park"]
    );
}

#[test]
fn the_time_of_an_open_body_starts_again_with_each_part_and_closes_only_after_its_end() {
    let armed = |fx: &[Effect]| {
        fx.iter()
            .any(|effect| matches!(effect, Effect::Deadline(Some(300))))
    };
    let mut out = open_request(b"ab");
    out.timeout_ms = Some(300);
    let mut conn = Conn::new(out, false);
    on_connect(&mut conn);
    assert!(armed(&upload(&mut conn, 123, b"c".to_vec(), false)));
    assert!(armed(&upload(&mut conn, 123, Vec::new(), true)));
    assert_eq!(kinds(&on_timer(&mut conn)), ["retire", "timeout", "close"]);

    let mut out = open_request(b"ab");
    out.timeout_ms = Some(300);
    let mut conn = Conn::new(out, false);
    on_connect(&mut conn);
    assert_eq!(kinds(&on_timer(&mut conn)), ["timeout"]);
    assert!(!armed(&upload(&mut conn, 123, Vec::new(), true)));
    assert_eq!(
        kinds(&on_data(&mut conn, ANSWER)),
        ["head", "retire", "end", "park"]
    );
}

#[test]
fn a_response_before_the_end_of_the_body_keeps_the_connection_for_the_rest() {
    let mut conn = Conn::new(open_request(b"ab"), false);
    on_connect(&mut conn);
    assert_eq!(kinds(&on_data(&mut conn, ANSWER)), ["head", "end"]);
    assert!(!conn.reusable());
    assert_eq!(
        writes(&upload(&mut conn, 123, b"c".to_vec(), false)),
        b"1\r\nc\r\n"
    );
    let last = upload(&mut conn, 123, Vec::new(), true);
    assert_eq!(writes(&last), b"0\r\n\r\n");
    assert_eq!(kinds(&last), ["retire", "settled", "park"]);
    assert!(conn.reusable());

    // The peer closes instead: the upload is over without an error.
    let mut conn = Conn::new(open_request(b"ab"), false);
    on_connect(&mut conn);
    on_data(&mut conn, ANSWER);
    assert_eq!(kinds(&on_eof(&mut conn)), ["retire", "close", "settled"]);
}
