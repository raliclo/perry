//! A stream request body: read chunk by chunk, sent as it is read.
//!
//! The transport engine holds no JS value. It names a body by a number and
//! asks for one chunk at a time ([`BodySource`]); this table roots the reader
//! that answers, and the error a request's rejection reports as its cause.

use super::*;
use crate::streams::{self, RsRef};
use crate::turnloop_client::{self, BodySource};
use perry_runtime::closure::JsThis;
use perry_runtime::gc::{RuntimeHandle, RuntimeHandleScope};
use perry_runtime::value::js_nanbox_get_pointer;
use perry_runtime::ClosureHeader;
use std::cell::RefCell;

struct Upload {
    id: usize,
    reader: u64,
    /// A read is waiting for its chunk.
    reading: bool,
    error: Option<u64>,
}

#[derive(Default)]
struct Uploads {
    next: usize,
    live: Vec<Upload>,
    /// Bodies whose response did not wait for them: the read that still waits
    /// cancels its stream, as undici does.
    answered: Vec<usize>,
}

impl Uploads {
    fn get(&mut self, id: usize) -> Option<&mut Upload> {
        self.live.iter_mut().find(|upload| upload.id == id)
    }
}

perry_runtime::perry_thread_local! {
    static UPLOADS: RefCell<Uploads> = RefCell::new(Uploads::default());
}

/// The readers and errors of bodies being sent: GC roots.
pub(super) fn visit_uploads<V: super::gc::FetchRootVisitor>(visitor: &mut V) {
    UPLOADS.with(|uploads| {
        for upload in &mut uploads.borrow_mut().live {
            visitor.visit_nanbox_u64_slot(&mut upload.reader);
            if let Some(error) = &mut upload.error {
                visitor.visit_nanbox_u64_slot(error);
            }
        }
    });
}

/// Lock `stream` as the body of a request about to be sent.
pub(super) unsafe fn begin(stream: RsRef) -> BodySource {
    super::gc::ensure_gc_registered();
    let reader = streams::js_readable_stream_get_reader(stream.value()).to_bits();
    let id = UPLOADS.with(|uploads| {
        let mut uploads = uploads.borrow_mut();
        uploads.next += 1;
        let id = uploads.next;
        uploads.live.push(Upload {
            id,
            reader,
            reading: false,
            error: None,
        });
        id
    });
    BodySource {
        id,
        pull: read_next,
        done: finish,
    }
}

/// The error of body `id`, which failed its request.
pub(super) fn take_error(id: usize) -> Option<u64> {
    UPLOADS.with(|uploads| uploads.borrow_mut().get(id)?.error.take())
}

/// The engine is done with body `id`. `cancel`: a response came that did not
/// wait for all of it.
fn finish(id: usize, cancel: bool) {
    if cancel && UPLOADS.with(|uploads| uploads.borrow_mut().get(id).is_some_and(|u| !u.reading)) {
        read_next(id);
    }
    UPLOADS.with(|uploads| {
        let mut uploads = uploads.borrow_mut();
        let waits = uploads.get(id).is_some_and(|upload| upload.reading);
        uploads.live.retain(|upload| upload.id != id);
        if cancel && waits {
            uploads.answered.push(id);
        }
    });
}

/// The signal of `fetch(request)` was aborted before the call: nothing is
/// sent, and a stream body is cancelled with the signal's reason.
pub(super) fn cancel_unsent(request: usize, signal: &RuntimeHandle<'_>) {
    let scope = RuntimeHandleScope::new();
    let reason = scope.root_nanbox_f64(abort_bridge::abort_reason(signal));
    if let Ok(RequestBody::Stream(stream)) = consume_request_body(request) {
        unsafe {
            let promise =
                streams::js_readable_stream_cancel(stream.value(), reason.get_nanbox_f64());
            perry_runtime::promise::js_promise_mark_internally_handled(promise);
        }
    }
}

fn read_next(id: usize) {
    let reader = UPLOADS.with(|uploads| {
        let mut uploads = uploads.borrow_mut();
        let upload = uploads.get(id)?;
        upload.reading = true;
        Some(upload.reader)
    });
    let Some(reader) = reader else {
        return;
    };
    unsafe {
        let scope = RuntimeHandleScope::new();
        let reader = scope.root_nanbox_u64(reader);
        let promise = scope.root_raw_mut_ptr(streams::js_reader_read(reader.get_nanbox_f64()));
        let closure = |info| {
            let closure = perry_runtime::closure::js_closure_alloc(info, 2);
            perry_runtime::closure::js_closure_set_capture_f64(closure, 0, id as f64);
            perry_runtime::closure::js_closure_set_capture_f64(closure, 1, reader.get_nanbox_f64());
            closure
        };
        let fulfilled = scope.root_raw_mut_ptr(closure(
            perry_runtime::fn_info!(on_chunk, 1; with_declared(1)),
        ));
        let rejected = closure(perry_runtime::fn_info!(on_error, 1; with_declared(1)));
        perry_runtime::promise::js_promise_then(
            promise.get_raw_mut_ptr(),
            fulfilled.get_raw_mut_ptr(),
            rejected,
        );
    }
}

fn captured_id(closure: *const ClosureHeader) -> usize {
    perry_runtime::closure::js_closure_get_capture_f64(closure, 0) as usize
}

/// The read of body `id` settled. `false`: its request is over.
fn settled(id: usize) -> bool {
    UPLOADS.with(|uploads| {
        let mut uploads = uploads.borrow_mut();
        let upload = uploads.get(id);
        upload.map(|upload| upload.reading = false).is_some()
    })
}

/// Whether body `id` belongs to a response that did not wait for it. Its read
/// settles once, so the entry goes.
fn take_answered(id: usize) -> bool {
    UPLOADS.with(|uploads| {
        let answered = &mut uploads.borrow_mut().answered;
        let at = answered.iter().position(|answered| *answered == id);
        at.map(|at| answered.swap_remove(at)).is_some()
    })
}

extern "C" fn on_chunk(closure: *const ClosureHeader, _this: JsThis, result: f64) -> f64 {
    let id = captured_id(closure);
    if settled(id) {
        unsafe {
            let scope = RuntimeHandleScope::new();
            let result = scope.root_nanbox_f64(result);
            let field = |name: &[u8]| {
                let key = js_string_from_bytes(name.as_ptr(), name.len() as u32);
                let object = js_nanbox_get_pointer(result.get_nanbox_f64())
                    as *const perry_runtime::ObjectHeader;
                perry_runtime::js_object_get_field_by_name_f64(object, key)
            };
            if perry_runtime::value::js_is_truthy(field(b"done")) != 0 {
                turnloop_client::upload_end(id);
            } else if let Some(bytes) = streams::body_chunk_bytes(field(b"value").to_bits()) {
                turnloop_client::upload_chunk(id, &bytes);
            } else {
                fail(
                    id,
                    fetch_type_error_bits("Received a chunk that is no string and no bytes"),
                );
            }
        }
    } else if take_answered(id) {
        let reader = perry_runtime::closure::js_closure_get_capture_f64(closure, 1);
        // A stream that has ended ignores the cancel. Nobody waits for it.
        unsafe {
            let promise = streams::js_reader_cancel(reader, f64::from_bits(TAG_UNDEFINED));
            perry_runtime::promise::js_promise_mark_internally_handled(promise);
        }
    }
    f64::from_bits(TAG_UNDEFINED)
}

extern "C" fn on_error(closure: *const ClosureHeader, _this: JsThis, reason: f64) -> f64 {
    let id = captured_id(closure);
    if settled(id) {
        fail(id, reason.to_bits());
    } else {
        take_answered(id);
    }
    f64::from_bits(TAG_UNDEFINED)
}

fn fail(id: usize, error: u64) {
    UPLOADS.with(|uploads| {
        if let Some(upload) = uploads.borrow_mut().get(id) {
            upload.error = Some(error);
        }
    });
    turnloop_client::upload_fail(id);
}
