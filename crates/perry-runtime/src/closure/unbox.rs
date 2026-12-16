//! Checked unboxing of dynamic-call callees.
//!
//! Split out of `dispatch.rs` to keep that module under the 2000-line cap.

use super::dispatch::throw_not_callable_named;

/// Unbox a dynamic-call callee to its closure pointer, throwing
/// `TypeError: value is not a function` when the value is not a heap
/// pointer.
///
/// Issue #5504: masking the callee's low 48 bits unconditionally and passing them to
/// `js_closure_callN` as a `*const ClosureHeader` is wrong for a non-callable NUMBER whose
/// mantissa's low 48 bits form an in-range address (e.g. `1e-8` → `0x798E_E230_8C3A`):
/// `get_valid_info`'s range check passes and the GC header read that
/// follows dereferences a wild pointer → SIGSEGV. A range check alone cannot distinguish a real
/// closure pointer from a mantissa-derived address; only a tag check on the full
/// NaN-boxed value can, and it must happen BEFORE the low-48 mask. This
/// runs at the codegen unbox site where the original `f64` is still
/// available. A callable value (closure, bound method/function, native
/// handle) is always `POINTER_TAG`; numbers, strings, bigints, booleans,
/// null and undefined are not, and throw here.
///
/// `C-unwind` is required because `throw_not_callable` can raise a Perry
/// exception through the system unwinder to generated code's landing pad.
/// A plain `extern "C"` boundary turns that catchable throw into
/// `panic_cannot_unwind` and aborts the process.
#[unsafe(no_mangle)]
pub extern "C-unwind" fn js_closure_unbox_callee_checked(callee: f64) -> i64 {
    js_closure_unbox_callee_checked_text(callee, std::ptr::null())
}

/// [`js_closure_unbox_callee_checked`] for a call site that names its callee:
/// `callee_text` is null or a static NUL-terminated string the
/// not-a-function TypeError prints (`f is not a function`).
#[unsafe(no_mangle)]
pub extern "C-unwind" fn js_closure_unbox_callee_checked_text(
    callee: f64,
    callee_text: *const std::ffi::c_char,
) -> i64 {
    let bits = callee.to_bits();
    if let Some(page) = crate::value::page_handle::callee(callee) {
        return page as i64;
    }
    if !matches!(
        bits & crate::value::TAG_MASK,
        crate::value::POINTER_TAG | crate::value::HANDLE_TAG
    ) {
        throw_not_callable_named(callee_text);
    }
    let ptr = (bits & crate::value::POINTER_MASK) as i64;
    if !callee_text.is_null() {
        super::dispatch::throw_unless_callable_named(
            ptr as *const super::ClosureHeader,
            callee_text,
        );
    }
    ptr
}

/// The member-call spelling of [`js_closure_unbox_callee_checked`] for the
/// fused `o.m(args)` lowering (#6475): the receiver travels to
/// `js_closure_callN` as the `this` argument, and nothing here reads it. No
/// closure keeps a call-time receiver in a capture, so the callee is unboxed
/// as is (#12209).
#[unsafe(no_mangle)]
pub extern "C-unwind" fn js_closure_unbox_callee_checked_rebind(callee: f64, receiver: f64) -> i64 {
    js_closure_unbox_callee_checked_rebind_text(callee, receiver, std::ptr::null())
}

/// [`js_closure_unbox_callee_checked_rebind`] for a call site that names its
/// callee: `callee_text` is null or a static NUL-terminated string the
/// not-a-function TypeError prints (`this.m is not a function`).
#[unsafe(no_mangle)]
pub extern "C-unwind" fn js_closure_unbox_callee_checked_rebind_text(
    callee: f64,
    _receiver: f64,
    callee_text: *const std::ffi::c_char,
) -> i64 {
    let bits = callee.to_bits();
    // A page function: the call site passes `receiver` as `this`.
    if let Some(page) = crate::value::page_handle::callee(callee) {
        return page as i64;
    }
    if !matches!(
        bits & crate::value::TAG_MASK,
        crate::value::POINTER_TAG | crate::value::HANDLE_TAG
    ) {
        throw_not_callable_named(callee_text);
    }
    (bits & crate::value::POINTER_MASK) as i64
}

/// Keepalive: generated code is the only caller (#6475).
#[cfg(feature = "keepalive-anchors")]
#[used(compiler)]
static KEEP_JS_CLOSURE_UNBOX_CALLEE_CHECKED_REBIND: extern "C-unwind" fn(f64, f64) -> i64 =
    js_closure_unbox_callee_checked_rebind;

// Compile-time ABI guards for both throw-capable generated-code boundaries.
const _: extern "C-unwind" fn(f64) -> i64 = js_closure_unbox_callee_checked;
const _: extern "C-unwind" fn(f64, f64) -> i64 = js_closure_unbox_callee_checked_rebind;
