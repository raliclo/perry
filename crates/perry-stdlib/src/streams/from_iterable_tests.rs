use super::*;
use std::cell::Cell;

thread_local! {
    static NEXT_CALLS: Cell<u32> = const { Cell::new(0) };
    static RETURNED: Cell<u64> = const { Cell::new(0) };
}

/// Answers its capture: an iterator result, or a promise of one.
extern "C" fn next(closure: *const ClosureHeader, _this: JsThis) -> f64 {
    NEXT_CALLS.with(|calls| calls.set(calls.get() + 1));
    captured(closure, 0)
}

extern "C" fn returned(closure: *const ClosureHeader, _this: JsThis, reason: f64) -> f64 {
    RETURNED.with(|seen| seen.set(reason.to_bits()));
    captured(closure, 0)
}

extern "C" fn iterator(closure: *const ClosureHeader, _this: JsThis) -> f64 {
    captured(closure, 0)
}

fn function(info: *const JsFunctionInfo, answer: f64) -> f64 {
    let scope = RuntimeHandleScope::new();
    let answer = scope.root_nanbox_f64(answer);
    let closure = js_closure_alloc(info, 1);
    capture(closure, 0, answer.get_nanbox_f64());
    f64::from_bits(JSValue::pointer(closure as *const u8).bits())
}

/// `{ [Symbol.asyncIterator]: () => ({ next: () => step, return: () => ({}) }) }`
unsafe fn iterable(scope: &RuntimeHandleScope, step: f64) -> RuntimeHandle<'_> {
    let step = scope.root_nanbox_f64(step);
    let object = || {
        scope.root_nanbox_f64(f64::from_bits(
            JSValue::object_ptr(js_object_alloc(0, 2) as *mut u8).bits(),
        ))
    };
    let (records, answer, source) = (object(), object(), object());
    let next = scope.root_nanbox_f64(function(
        perry_runtime::fn_info!(next, 0; with_declared(0)),
        step.get_nanbox_f64(),
    ));
    let returned = scope.root_nanbox_f64(function(
        perry_runtime::fn_info!(returned, 1; with_declared(1)),
        answer.get_nanbox_f64(),
    ));
    for (name, method) in [("next", &next), ("return", &returned)] {
        let key = scope.root_string_ptr(js_string_from_bytes(name.as_ptr(), name.len() as u32));
        js_object_set_field_by_name(
            js_nanbox_get_pointer(records.get_nanbox_f64()) as *mut ObjectHeader,
            key.get_raw_const_ptr(),
            method.get_nanbox_f64(),
        );
    }
    let open = function(
        perry_runtime::fn_info!(iterator, 0; with_declared(0)),
        records.get_nanbox_f64(),
    );
    let symbol = perry_runtime::symbol::well_known_symbol("asyncIterator");
    perry_runtime::symbol::js_object_set_symbol_property(
        source.get_nanbox_f64(),
        f64::from_bits(JSValue::pointer(symbol as *const u8).bits()),
        open,
    );
    NEXT_CALLS.with(|calls| calls.set(0));
    RETURNED.with(|seen| seen.set(0));
    source
}

fn next_calls() -> u32 {
    while js_promise_run_microtasks() != 0 {}
    NEXT_CALLS.with(Cell::get)
}

fn result(value: f64) -> f64 {
    f64::from_bits(unsafe { build_iter_result(value.to_bits(), false) })
}

unsafe fn read_value(promise: &RuntimeHandle<'_>) -> f64 {
    let promise = promise.get_raw_mut_ptr::<Promise>();
    assert_eq!(js_promise_state(promise), 1);
    stream_object_field(js_promise_value(promise), b"value")
}

/// Nothing runs before the first read, and each read is one `next()`.
#[test]
fn one_next_for_each_read() {
    let _serial = super::super::tests::serial_guard();
    unsafe {
        let scope = RuntimeHandleScope::new();
        let source = iterable(&scope, result(7.0));
        let stream =
            scope.root_nanbox_f64(js_readable_stream_from_iterable(source.get_nanbox_f64()));
        assert_eq!(next_calls(), 0);
        let reader = scope.root_nanbox_f64(js_readable_stream_get_reader(stream.get_nanbox_f64()));
        assert_eq!(next_calls(), 0);
        for reads in 1..4 {
            let read = scope.root_raw_mut_ptr(js_reader_read(reader.get_nanbox_f64()));
            assert_eq!(next_calls(), reads);
            assert_eq!(read_value(&read), 7.0);
        }
        // Reads parked together are all served.
        let parked =
            [(); 2].map(|()| scope.root_raw_mut_ptr(js_reader_read(reader.get_nanbox_f64())));
        assert_eq!(next_calls(), 5);
        for read in &parked {
            assert_eq!(read_value(read), 7.0);
        }
    }
}

/// A step that waits keeps the pull open. Only the stream and the pending
/// step hold the iterator, and both keep it across collections.
#[test]
fn a_pending_step_keeps_the_stream_open_across_collections() {
    let _serial = super::super::tests::serial_guard();
    unsafe {
        let scope = RuntimeHandleScope::new();
        let step = scope.root_raw_mut_ptr(js_promise_new());
        let reader = {
            let inner = RuntimeHandleScope::new();
            let source = iterable(&inner, box_promise(step.get_raw_mut_ptr()));
            let stream = js_readable_stream_from_iterable(source.get_nanbox_f64());
            js_readable_stream_get_reader(stream)
        };
        let reader = scope.root_nanbox_f64(reader);
        let read = scope.root_raw_mut_ptr(js_reader_read(reader.get_nanbox_f64()));
        assert_eq!(next_calls(), 1);
        perry_runtime::gc::js_gc_collect();
        assert_eq!(js_promise_state(read.get_raw_mut_ptr()), 0);
        let settled = result(9.0);
        js_promise_resolve(step.get_raw_mut_ptr(), settled);
        assert_eq!(next_calls(), 1, "no read waits, so nothing is pulled");
        assert_eq!(read_value(&read), 9.0);

        js_reader_cancel(reader.get_nanbox_f64(), 5.0);
        assert_eq!(next_calls(), 1);
        assert_eq!(RETURNED.with(Cell::get), 5.0f64.to_bits());
    }
}
