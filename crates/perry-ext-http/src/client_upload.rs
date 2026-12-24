//! A request body that goes out while the program writes it.
//!
//! The first `write()` sends the head, chunked unless the caller gave a length,
//! at the end of its turn, so that an `end()` in the same turn makes one write.
//! Each later chunk follows it to the connection. Requests whose framing Node
//! leaves to the caller, that wait for `100 Continue` or upgrade send the whole
//! body at `end()`.

use super::*;

/// How far a request's body got.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Upload {
    /// It is collected and goes out with `end()`.
    #[default]
    Collected,
    /// The request waits for the end of the turn or for its socket. Chunks
    /// collect until then.
    Queued,
    /// The connection has the request and gets each chunk.
    Started,
}

/// What the transport is told about the body it starts with.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Body {
    /// All of it, with a known length.
    #[default]
    Whole,
    /// The first part; more follows.
    Open,
    /// All parts, of a body whose head could not know the length.
    Ended,
}

/// Where a request's `'timeout'` comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TimeoutSource {
    /// The connection's deadline, which closed the exchange.
    Closed,
    /// The body is still open: nothing is closed.
    OpenBody,
    /// `request.setTimeout()`'s own timer.
    Timer,
}

fn header_has(req: &ClientRequestHandle, name: &str, token: &str) -> bool {
    req.headers.iter().any(|(key, value)| {
        key.eq_ignore_ascii_case(name)
            && (token.is_empty() || value.to_ascii_lowercase().contains(token))
    })
}

fn may_start(req: &ClientRequestHandle) -> bool {
    let http = req.url.starts_with("http://") || req.url.starts_with("https://");
    // Node adds no chunked encoding of its own for these methods.
    let bare = matches!(
        req.method.to_ascii_uppercase().as_str(),
        "GET" | "HEAD" | "DELETE" | "OPTIONS" | "TRACE" | "CONNECT"
    );
    let framed =
        header_has(req, "content-length", "") || header_has(req, "transfer-encoding", "chunked");
    http && (!bare || framed)
        && !req.expects_continue
        && !continue_client::wants_continue(&req.headers)
        && !header_has(req, "connection", "upgrade")
        && !header_has(req, "te", "trailers")
}

/// The body state a dispatch starts with.
pub(crate) fn body_of(request: Handle) -> Body {
    perry_ffi::get_handle::<ClientRequestHandle>(request).map_or(Body::Whole, |req| {
        match (req.upload, req.ended) {
            (Upload::Collected, _) => Body::Whole,
            (_, false) => Body::Open,
            (_, true) => Body::Ended,
        }
    })
}

/// Start the exchange of a request that sends its body in parts, now that its
/// socket is there. `false` for any other request.
///
/// # Safety
///
/// Runs on the request's own thread.
pub(crate) unsafe fn start(request: Handle) -> bool {
    let Some(req) =
        get_handle_mut::<ClientRequestHandle>(request).filter(|req| req.upload == Upload::Queued)
    else {
        return false;
    };
    if req.connection != agent::Connection::Waiting {
        let snapshot = request_snapshot(req);
        unsafe { dispatch_request_snapshot(request, snapshot) };
        if let Some(req) = get_handle_mut::<ClientRequestHandle>(request) {
            req.upload = Upload::Started;
            req.body = Vec::new();
        }
    }
    true
}

/// Send what `req.body` holds, starting the exchange if need be.
///
/// # Safety
///
/// As [`start`].
pub(crate) unsafe fn advance(request: Handle) {
    if client_events::request_gone(request) {
        return;
    }
    let Some(req) = get_handle_mut::<ClientRequestHandle>(request) else {
        return;
    };
    match req.upload {
        Upload::Queued if req.ended => _ = unsafe { start(request) },
        Upload::Queued => {}
        Upload::Started => {
            let (bytes, last) = (std::mem::take(&mut req.body), req.ended);
            if last || !bytes.is_empty() {
                client_turnloop::upload(request, bytes, last);
            }
        }
        Upload::Collected if !req.ended && may_start(req) => {
            req.upload = Upload::Queued;
            start_after_turn(request);
        }
        Upload::Collected => {}
    }
}

/// Start the exchange on the next tick, as Node uncorks the first write there.
fn start_after_turn(request: Handle) {
    unsafe extern "C" {
        fn js_queue_next_tick(callback: i64);
    }
    unsafe extern "C" fn turn(
        closure: *const perry_ffi::RawClosureHeader,
        _: perry_ffi::JsThis,
    ) -> f64 {
        unsafe {
            let request = client_payloads::capture_handle_at(closure, 0);
            if !client_events::request_gone(request) {
                start(request);
            }
        }
        f64::from_bits(TAG_UNDEFINED)
    }
    let closure = perry_ffi::alloc_closure(
        perry_ffi::js_function_info!(turn, 0; with_flags(perry_ffi::FN_BUILTIN)),
        1,
    );
    // The boxed handle keeps the request's id until the turn.
    unsafe {
        perry_ffi::set_closure_capture_f64(closure, 0, client_payloads::handle_capture(request));
        js_queue_next_tick(closure as i64);
    }
}

/// `end()` of a request whose head is fixed: `false` for any other.
///
/// # Safety
///
/// As [`advance`].
pub(crate) unsafe fn end(request: Handle) -> bool {
    let first = match get_handle_mut::<ClientRequestHandle>(request) {
        Some(req) if req.upload != Upload::Collected => !std::mem::replace(&mut req.ended, true),
        _ => return false,
    };
    if first {
        moved(request);
        push_event(PendingHttpEvent::Flushed {
            request_handle: request,
        });
        unsafe { advance(request) };
    }
    true
}

/// Whether bytes of the request still wait for its socket.
pub(crate) fn pending(request: Handle) -> bool {
    match perry_ffi::get_handle::<ClientRequestHandle>(request).map(|req| req.upload) {
        Some(Upload::Queued) => true,
        Some(Upload::Started) => client_turnloop::upload_pending(request),
        _ => false,
    }
}

/// A part of the body moved: the time of `setTimeout()` starts again.
pub(crate) fn moved(request: Handle) {
    if let Some(req) = get_handle_mut::<ClientRequestHandle>(request) {
        req.upload_moved = Some(std::time::Instant::now());
    }
}

/// What is left of the time of `setTimeout()` for a body sent in parts that
/// moved since the timer began.
pub(crate) fn time_left(request: Handle) -> Option<u64> {
    let req = perry_ffi::get_handle::<ClientRequestHandle>(request)?;
    if req.upload == Upload::Collected {
        return None;
    }
    let quiet = req.upload_moved?.elapsed().as_millis() as u64;
    req.timeout_ms?.checked_sub(quiet).filter(|&left| left > 0)
}

/// Queue the callbacks and the `'drain'` that written chunks owe.
pub(crate) fn announce_written(request: Handle) {
    let owed = get_handle_mut::<ClientRequestHandle>(request).is_some_and(|req| {
        let owed = req.need_drain || !req.pending_write_callbacks.is_empty();
        owed && !std::mem::replace(&mut req.written_queued, true)
    });
    if owed {
        push_event(PendingHttpEvent::Written {
            request_handle: request,
        });
    }
}

/// The response is complete while the program still writes: the exchange ends,
/// and its socket is free, with the upload.
pub(crate) fn outlives_response(request: Handle) -> bool {
    perry_ffi::get_handle::<ClientRequestHandle>(request)
        .is_some_and(|req| req.upload == Upload::Started && !req.ended)
}
