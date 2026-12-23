//! `write()` and `end()` of a client `Http2Stream`, which send its request body.

use super::*;

use perry_ffi::{alloc_string, get_handle, get_handle_mut, JsValue, StringHeader};

use crate::server::request::handle_to_pointer_f64;
use crate::server::types::{jsvalue_to_body_bytes, jsvalue_to_owned_string};

/// A stream of a client's session, or of one that is gone.
pub(crate) fn is_client_stream(handle: i64) -> bool {
    get_handle::<Http2StreamHandle>(handle).is_some_and(|stream| {
        get_handle::<Http2SessionHandle>(stream.session_handle)
            .is_none_or(|session| session.session_type != 0)
    })
}

/// Run `method` on a client stream, or `None` for one that every stream has.
pub(super) unsafe fn dispatch(handle: i64, method: &str, args: &[f64]) -> Option<f64> {
    if !matches!(method, "write" | "end") || !is_client_stream(handle) {
        return None;
    }
    let roots = perry_ffi::TransientRootScope::enter();
    let (chunk, callback) = unsafe { write_arguments(&roots, args) };
    let stream = get_handle_mut::<Http2StreamHandle>(handle)?;
    let answer = if method == "write" {
        if stream.request_started || stream.turnloop_responded {
            queue_turnloop_stream_error(handle, "ERR_STREAM_WRITE_AFTER_END");
            return Some(bool_value(false));
        }
        stream.written.extend_from_slice(&chunk);
        bool_value(true)
    } else {
        let mut body = std::mem::take(&mut stream.written);
        body.extend_from_slice(&chunk);
        start_client_request(handle, body);
        handle_to_pointer_f64(handle)
    };
    queue_callback(callback);
    Some(answer)
}

/// The bytes and the callback of `write(chunk[, encoding][, callback])` and
/// `end([chunk[, encoding]][, callback])`; 0 for no callback. The callback is
/// rooted before the bytes are decoded, which allocates.
unsafe fn write_arguments(
    roots: &perry_ffi::TransientRootScope,
    args: &[f64],
) -> (Vec<u8>, perry_ffi::TransientRootedAddr) {
    unsafe extern "C" {
        fn js_encoding_tag_from_value(value: f64) -> i32;
        fn js_buffer_from_string(
            text: *const StringHeader,
            encoding: i32,
        ) -> *mut perry_ffi::BufferHeader;
    }
    let is_function = |value: &f64| unsafe { js_value_is_closure(value.to_bits() as i64) != 0 };
    let is_string = |value: f64| JsValue::from_bits(value.to_bits()).is_any_string();
    let callback = args
        .iter()
        .find(|value| is_function(value))
        .map_or(0, |value| closure_arg(Some(*value)));
    let callback = roots.root_addr(callback);
    let bytes = match args.first() {
        Some(chunk) if !is_function(chunk) => {
            let encoding = args.get(1).copied().filter(|value| is_string(*value));
            match (encoding, jsvalue_to_owned_string(*chunk)) {
                (Some(encoding), Some(text)) if is_string(*chunk) => unsafe {
                    let tag = js_encoding_tag_from_value(encoding);
                    let buffer = js_buffer_from_string(alloc_string(&text).as_raw(), tag);
                    perry_ffi::bytes::no_gc(|scope| {
                        perry_ffi::read_buffer_bytes(buffer, scope)
                            .map_or(Vec::new(), <[u8]>::to_vec)
                    })
                },
                _ => jsvalue_to_body_bytes(*chunk).unwrap_or_default(),
            }
        }
        _ => Vec::new(),
    };
    (bytes, callback)
}

/// Call `callback` on the next tick; 0 is none.
fn queue_callback(callback: perry_ffi::TransientRootedAddr) {
    unsafe extern "C" {
        fn js_queue_next_tick(callback: i64);
    }
    if callback.get() != 0 {
        // SAFETY: a live closure pointer; the runtime roots what it queues.
        unsafe { js_queue_next_tick(callback.get()) };
    }
}
