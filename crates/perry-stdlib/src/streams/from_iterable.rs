//! `ReadableStream.from(iterable)`: a pull source over an iterator (WHATWG
//! ReadableStreamFromIterable).
//!
//! The stream has highWaterMark 0, so nothing runs until a consumer asks:
//! each pull is one `next()`, and a pull whose step is a promise stays pending
//! until it settles. `cancel(reason)` is the iterator's `return(reason)`.
//! The pull and cancel algorithms are closures that capture the iterator; the
//! stream's slots hold them until it closes, errors or is cancelled, and a
//! pending step's reactions hold the controller, so the collector sees both.

use super::from_source::{async_iterator_method, is_callable_value, ptr_addr_from_nanbox};
use super::subclass::box_promise;
use super::*;
use perry_runtime::gc::{RuntimeHandle, RuntimeHandleScope};

const UNDEFINED: f64 = f64::from_bits(TAG_UNDEFINED);

/// Captures of the pull closure, the first two shared by the cancel closure.
const ITERATOR: u32 = 0;
/// 1 for a sync iterator, whose values may themselves be promises.
const SYNC: u32 = 1;
/// The iterator's `next`, read once (GetIterator's [[NextMethod]]).
const NEXT: u32 = 2;

#[unsafe(no_mangle)]
pub unsafe extern "C" fn js_readable_stream_from_iterable(value: f64) -> f64 {
    ensure_gc_registered();
    let scope = RuntimeHandleScope::new();
    let (iterator, sync) = open_iterator(&scope, value);
    let next = scope.root_nanbox_f64(stream_object_field(iterator.get_nanbox_f64(), b"next"));
    let pull = scope.root_raw_mut_ptr(js_closure_alloc(
        perry_runtime::fn_info!(from_iterable_pull, 1; with_declared(1)),
        3,
    ));
    let cancel = scope.root_raw_mut_ptr(js_closure_alloc(
        perry_runtime::fn_info!(from_iterable_cancel, 1; with_declared(1)),
        2,
    ));
    for closure in [&pull, &cancel] {
        closure.with_mut_ptr(|closure| {
            capture(closure, ITERATOR, iterator.get_nanbox_f64());
            capture(closure, SYNC, f64::from(u8::from(sync)));
        });
    }
    pull.with_mut_ptr(|pull| capture(pull, NEXT, next.get_nanbox_f64()));
    let id = pull.with_mut_ptr(|pull: *mut ClosureHeader| {
        cancel.with_mut_ptr(|cancel: *mut ClosureHeader| {
            alloc_readable(0, pull as i64, cancel as i64, 0.0)
        })
    });
    with_rs(RsRef(id), |s| {
        s.started = true;
        // `alloc_readable` raises a default stream's highWaterMark to 1.
        s.high_water_mark = 0.0;
    });
    stream_value(id)
}

fn capture(closure: *mut ClosureHeader, index: u32, value: f64) {
    perry_runtime::closure::js_closure_set_capture_f64(closure, index, value);
}

fn captured(closure: *const ClosureHeader, index: u32) -> f64 {
    perry_runtime::closure::js_closure_get_capture_f64(closure, index)
}

/// GetIterator(value, async), and whether the iterator is a sync one.
unsafe fn open_iterator<'s>(
    scope: &'s RuntimeHandleScope,
    value: f64,
) -> (RuntimeHandle<'s>, bool) {
    let value = scope.root_nanbox_f64(value);
    let jv = JSValue::from_bits(value.get_nanbox_f64().to_bits());
    if jv.is_undefined() || jv.is_null() {
        throw_type_error(&format!(
            "Cannot read properties of {} (reading 'Symbol(Symbol.asyncIterator)')",
            if jv.is_null() { "null" } else { "undefined" }
        ));
    }
    let method = JSValue::from_bits(async_iterator_method(value.get_nanbox_f64()).to_bits());
    if !method.is_undefined() && !method.is_null() {
        let method = f64::from_bits(method.bits());
        if !is_callable_value(method) {
            throw_not_iterable(value.get_nanbox_f64());
        }
        let iterator = js_native_call_value(method, value.get_nanbox_f64(), std::ptr::null(), 0);
        if !is_object(iterator) {
            throw_type_error_with_code(
                "Invalid state: The iterator method must return an object",
                "ERR_INVALID_STATE",
            );
        }
        return (scope.root_nanbox_f64(iterator), false);
    }
    // A bare-handle stream (a zlib transform) has no property to hold
    // `Symbol.asyncIterator`; the runtime knows its iterator.
    let handle = ptr_addr_from_nanbox(value.get_nanbox_f64())
        .is_some_and(perry_runtime::value::addr_class::is_handle_band);
    if handle {
        let iterator = perry_runtime::array::js_get_async_iterator(value.get_nanbox_f64());
        return (scope.root_nanbox_f64(iterator), false);
    }
    let iterator =
        perry_runtime::symbol::get_iterator_or_throw(value.get_nanbox_f64(), throw_not_iterable);
    (scope.root_nanbox_f64(iterator), true)
}

fn throw_not_iterable(value: f64) -> ! {
    unsafe {
        let inspected = perry_runtime::builtins::js_util_inspect(value, UNDEFINED);
        let text = js_string_value_to_string(inspected, false).unwrap_or_default();
        throw_type_error_with_code(&format!("{text} must be iterable"), "ERR_ARG_NOT_ITERABLE")
    }
}

fn is_object(value: f64) -> bool {
    JSValue::from_bits(value.to_bits()).is_pointer()
}

/// Reads `done` and `value` of an iterator result, `None` when it is done.
/// Both may be getters.
unsafe fn step_value(result: &RuntimeHandle<'_>, method: &str) -> Option<f64> {
    if !is_object(result.get_nanbox_f64()) {
        throw_not_an_object(method);
    }
    let done = stream_object_field(result.get_nanbox_f64(), b"done");
    if perry_runtime::value::js_is_truthy(done) != 0 {
        return None;
    }
    Some(stream_object_field(result.get_nanbox_f64(), b"value"))
}

unsafe fn throw_not_an_object(method: &str) -> ! {
    throw_type_error_with_code(
        &format!(
            "Invalid state: The promise returned by the iterator.{method}() method must fulfill with an object"
        ),
        "ERR_INVALID_STATE",
    )
}

pub(super) unsafe fn call_iterator_next(iterator: f64, next: f64) -> f64 {
    if is_callable_value(next) {
        return js_native_call_value(next, iterator, std::ptr::null(), 0);
    }
    // Built-in iterators answer `next` by method dispatch; for any other
    // receiver this throws the "not a function" TypeError.
    perry_runtime::object::js_native_call_method(
        iterator,
        b"next".as_ptr() as *const i8,
        4,
        std::ptr::null(),
        0,
    )
}

/// A consumer waits for a chunk now: a parked read or a whole-body read.
fn is_wanted(controller: f64) -> bool {
    with_rs(RsRef(controller_stream_id(controller)), |s| {
        s.state == ReadableState::Readable
            && (s.read_request_count() != 0 || s.body_consumer.is_some())
    })
    .unwrap_or(false)
}

fn is_readable(controller: f64) -> bool {
    with_rs(RsRef(controller_stream_id(controller)), |s| {
        s.state == ReadableState::Readable
    })
    .unwrap_or(false)
}

/// The pull algorithm. A step that needs no wait is delivered at once, and the
/// next one is taken while a consumer still wants a chunk; a step that is a
/// promise ends the pull with the promise of its delivery.
extern "C" fn from_iterable_pull(
    closure: *const ClosureHeader,
    _this: JsThis,
    controller: f64,
) -> f64 {
    unsafe {
        let scope = RuntimeHandleScope::new();
        let controller = scope.root_nanbox_f64(controller);
        let iterator = scope.root_nanbox_f64(captured(closure, ITERATOR));
        let next = scope.root_nanbox_f64(captured(closure, NEXT));
        let sync = captured(closure, SYNC) != 0.0;
        loop {
            let step_scope = RuntimeHandleScope::new();
            let step = call_iterator_next(iterator.get_nanbox_f64(), next.get_nanbox_f64());
            // An async iterator's step is awaited; a sync iterator's value is.
            let awaited = if sync {
                let step = step_scope.root_nanbox_f64(step);
                match step_value(&step, "next") {
                    Some(value) => value,
                    None => {
                        close(controller.get_nanbox_f64());
                        return UNDEFINED;
                    }
                }
            } else {
                step
            };
            let awaited = step_scope.root_nanbox_f64(js_assimilate_thenable(awaited));
            if js_value_is_promise(awaited.get_nanbox_f64()) != 0 {
                let info = if sync {
                    perry_runtime::fn_info!(from_iterable_value_settled, 1; with_declared(1))
                } else {
                    perry_runtime::fn_info!(from_iterable_step_settled, 1; with_declared(1))
                };
                return then(&step_scope, &awaited, info, controller.get_nanbox_f64());
            }
            if sync {
                enqueue(controller.get_nanbox_f64(), awaited.get_nanbox_f64());
            } else {
                deliver(&controller, &awaited);
            }
            if !is_wanted(controller.get_nanbox_f64()) {
                return UNDEFINED;
            }
        }
    }
}

/// `promise.then(info)`, the reaction capturing `captured`.
unsafe fn then(
    scope: &RuntimeHandleScope,
    promise: &RuntimeHandle<'_>,
    info: *const JsFunctionInfo,
    captured: f64,
) -> f64 {
    let captured = scope.root_nanbox_f64(captured);
    let reaction = js_closure_alloc(info, 1);
    capture(reaction, 0, captured.get_nanbox_f64());
    let promise = js_nanbox_get_pointer(promise.get_nanbox_f64()) as *mut Promise;
    box_promise(js_promise_then(promise, reaction, std::ptr::null_mut()))
}

extern "C" fn from_iterable_step_settled(
    closure: *const ClosureHeader,
    _this: JsThis,
    step: f64,
) -> f64 {
    let scope = RuntimeHandleScope::new();
    let controller = scope.root_nanbox_f64(captured(closure, 0));
    let step = scope.root_nanbox_f64(step);
    unsafe { deliver(&controller, &step) };
    UNDEFINED
}

extern "C" fn from_iterable_value_settled(
    closure: *const ClosureHeader,
    _this: JsThis,
    value: f64,
) -> f64 {
    unsafe { enqueue(captured(closure, 0), value) };
    UNDEFINED
}

/// Hand one settled iterator result to the stream.
unsafe fn deliver(controller: &RuntimeHandle<'_>, step: &RuntimeHandle<'_>) {
    match step_value(step, "next") {
        Some(value) => enqueue(controller.get_nanbox_f64(), value),
        None => close(controller.get_nanbox_f64()),
    }
}

/// The stream may have been cancelled while the step was pending: it takes
/// nothing more then.
unsafe fn enqueue(controller: f64, chunk: f64) {
    if is_readable(controller) {
        js_readable_stream_controller_enqueue(controller, chunk);
    }
}

unsafe fn close(controller: f64) {
    if is_readable(controller) {
        js_readable_stream_controller_close(controller);
    }
}

/// The cancel algorithm: `iterator.return(reason)`, when there is one.
extern "C" fn from_iterable_cancel(
    closure: *const ClosureHeader,
    _this: JsThis,
    reason: f64,
) -> f64 {
    unsafe {
        let scope = RuntimeHandleScope::new();
        let reason = scope.root_nanbox_f64(reason);
        let iterator = scope.root_nanbox_f64(captured(closure, ITERATOR));
        let sync = captured(closure, SYNC) != 0.0;
        let method = stream_object_field(iterator.get_nanbox_f64(), b"return");
        let jv = JSValue::from_bits(method.to_bits());
        if jv.is_undefined() || (sync && jv.is_null()) {
            return UNDEFINED;
        }
        if !is_callable_value(method) {
            throw_type_error("The iterator's return property is not a function");
        }
        let args = [reason.get_nanbox_f64()];
        let result = js_native_call_value(method, iterator.get_nanbox_f64(), args.as_ptr(), 1);
        let result = scope.root_nanbox_f64(if sync {
            result
        } else {
            js_assimilate_thenable(result)
        });
        if !sync && js_value_is_promise(result.get_nanbox_f64()) != 0 {
            return then(
                &scope,
                &result,
                perry_runtime::fn_info!(from_iterable_returned, 1; with_declared(1)),
                UNDEFINED,
            );
        }
        from_iterable_returned(
            std::ptr::null(),
            JsThis::from_f64(UNDEFINED),
            result.get_nanbox_f64(),
        )
    }
}

extern "C" fn from_iterable_returned(
    _closure: *const ClosureHeader,
    _this: JsThis,
    result: f64,
) -> f64 {
    if !is_object(result) {
        unsafe { throw_not_an_object("return") };
    }
    UNDEFINED
}

#[cfg(test)]
#[path = "from_iterable_tests.rs"]
mod tests;
