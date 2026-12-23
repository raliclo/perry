//! The Blob and Response body bridges, and the `renderToReadableStream` backend.

use super::{
    alloc_readable, alloc_readable_from_bytes, js_nanbox_get_pointer, rs_rec, stream_value,
    JSValue, ReadableState, RsRef, POINTER_MASK, TAG_UNDEFINED,
};

// Refs #915 (effect smoke fallback path): the `crate::fetch::*` helpers
// referenced below only exist behind the `web-fetch` feature, so the
// streams-only auto-optimize build (`bundled-streams` alone, no
// `web-fetch`) failed to compile. Gate the two blob/response constructors
// on `web-fetch` and provide no-op stubs when it's off — anything that
// actually needs a Blob/Response went through `web-fetch` anyway. (#5174:
// these track `fetch.rs`, which moved from `http-client` to `web-fetch`.)
#[cfg(feature = "web-fetch")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn js_readable_stream_from_blob(blob_id: f64) -> f64 {
    let bytes = crate::fetch::blob_bytes_clone(blob_id as usize).unwrap_or_default();
    alloc_readable_from_bytes(bytes).value()
}

#[cfg(not(feature = "web-fetch"))]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn js_readable_stream_from_blob(_blob_id: f64) -> f64 {
    alloc_readable_from_bytes(Vec::new()).value()
}

#[cfg(feature = "web-fetch")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn js_readable_stream_from_response(resp_id: f64) -> f64 {
    crate::fetch::response_body_stream(resp_id as usize)
}

#[cfg(not(feature = "web-fetch"))]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn js_readable_stream_from_response(_resp_id: f64) -> f64 {
    alloc_readable_from_bytes(Vec::new()).value()
}

pub(super) fn ptr_addr_from_nanbox(value: f64) -> Option<usize> {
    let bits = value.to_bits();
    let top = bits >> 48;
    if top == 0x7FFD || top == 0x7FFF {
        Some((bits & POINTER_MASK) as usize)
    } else if top == 0 && perry_runtime::value::addr_class::is_above_handle_band(bits as usize) {
        Some(bits as usize)
    } else {
        None
    }
}

pub(super) unsafe fn is_callable_value(value: f64) -> bool {
    let raw = js_nanbox_get_pointer(value);
    raw >= 0x10000 && perry_runtime::closure::is_closure_ptr(raw as usize)
}

/// `value[Symbol.asyncIterator]`.
pub(super) unsafe fn async_iterator_method(value: f64) -> f64 {
    let sym = perry_runtime::symbol::well_known_symbol("asyncIterator");
    if sym.is_null() {
        return f64::from_bits(TAG_UNDEFINED);
    }
    let sym_value = f64::from_bits(JSValue::pointer(sym as *const u8).bits());
    perry_runtime::symbol::js_object_get_symbol_property(value, sym_value)
}

/// Whether `value` has a callable `Symbol.asyncIterator` (without calling it).
pub(crate) unsafe fn has_async_iterator(value: f64) -> bool {
    is_callable_value(async_iterator_method(value))
}

/// #1671: `renderToReadableStream` stream backend. Builds a closed
/// single-chunk readable stream carrying the already-rendered HTML string, so
/// hono's `renderToReadableStream(<App/>)` returns a real Web stream that
/// `getReader()` / `for await` can drain. Registered into the runtime via
/// `js_register_jsx_render_stream` from `js_stdlib_init_dispatch` when
/// `bundled-streams` is linked; absent that, the runtime thunk returns the
/// rendered HTML node directly (degraded but usable).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn js_jsx_render_stream_from_value(html_value: f64) -> f64 {
    let scope = perry_runtime::gc::RuntimeHandleScope::new();
    let html = scope.root_nanbox_f64(html_value);
    let id = alloc_readable(0, 0, 0, 1.0);
    if let Some(s) = rs_rec(RsRef(id)).as_deref_mut() {
        s.push_chunk(html.get_nanbox_u64(), 1.0);
        s.started = true;
        s.state = ReadableState::Closed;
    }
    stream_value(id)
}
