//! `pipeline()` into a destination that was ended before the pipeline began.
use super::*;
use crate::closure::{js_closure_get_capture_f64, ClosureHeader};

/// A chunk for a destination that was ended before the pipeline began.
extern "C" fn pipeline_ended_destination_callback(
    closure: *const ClosureHeader,
    this: crate::closure::JsThis,
    _chunk: f64,
) -> f64 {
    let scope = crate::gc::RuntimeHandleScope::new();
    let closure = scope.root_raw_const_ptr(closure);
    let err = writable_write_after_end_error();
    closure.with_const_ptr(|closure| pipeline_error_callback(closure, this, err))
}

/// An ended destination finished or closed. A chunk that the stage before it
/// has now still reports the write after end; the check comes after that.
extern "C" fn pipeline_ended_destination_finished(
    closure: *const ClosureHeader,
    _this: crate::closure::JsThis,
) -> f64 {
    let check = js_closure_get_capture_f64(closure, 0);
    crate::timer::js_set_immediate_callback(raw_ptr_from_value(check) as i64);
    f64::from_bits(TAG_UNDEFINED)
}

/// Settle a pipeline whose ended destination has finished. Only a stage with
/// node:stream's state tells that it has delivered everything.
extern "C" fn pipeline_ended_destination_check(
    closure: *const ClosureHeader,
    this: crate::closure::JsThis,
) -> f64 {
    let scope = crate::gc::RuntimeHandleScope::new();
    let stages = scope.root_nanbox_f64(js_closure_get_capture_f64(closure, 2));
    let source = rooted_array_at(&stages, rooted_array_len(&stages) - 2);
    if get_hidden_value(source, hidden_readable_flag_key()).is_some() {
        return pipeline_success_callback(closure, this);
    }
    let callback = scope.root_nanbox_f64(js_closure_get_capture_f64(closure, 1));
    if mark_pipeline_callback_called(js_closure_get_capture_f64(closure, 0)) {
        fail_pipeline_after_its_last_stage(&stages, &callback);
    }
    f64::from_bits(TAG_UNDEFINED)
}

/// The last of `stages` is not piped to. A chunk for it fails the pipeline;
/// when it finishes first, its source decides ([`pipeline_ended_destination_check`]).
pub(super) fn add_ended_destination_listeners(
    stages: &crate::gc::RuntimeHandle<'_>,
    callback: &crate::gc::RuntimeHandle<'_>,
    state: &crate::gc::RuntimeHandle<'_>,
) {
    let scope = crate::gc::RuntimeHandleScope::new();
    let len = rooted_array_len(stages);
    let close_event = scope.root_nanbox_f64(literal_string_value(b"close"));
    let data_event = scope.root_nanbox_f64(literal_string_value(b"data"));
    let chunk = rooted_closure(
        &scope,
        crate::fn_info!(pipeline_ended_destination_callback, 1; with_declared(1)),
        &[state, callback, stages],
    );
    add_pipeline_listener(
        rooted_array_at(stages, len - 2),
        b"data",
        data_event.get_nanbox_f64(),
        chunk.get_nanbox_f64(),
    );
    let check = rooted_closure(
        &scope,
        crate::fn_info!(pipeline_ended_destination_check, 0; with_declared(0)),
        &[state, callback, stages],
    );
    let finished = rooted_closure(
        &scope,
        crate::fn_info!(pipeline_ended_destination_finished, 0; with_declared(0)),
        &[&check],
    );
    let finish_event = scope.root_nanbox_f64(literal_string_value(b"finish"));
    for (name, event) in [
        (b"finish".as_slice(), &finish_event),
        (b"close".as_slice(), &close_event),
    ] {
        add_pipeline_listener(
            rooted_array_at(stages, len - 1),
            name,
            event.get_nanbox_f64(),
            finished.get_nanbox_f64(),
        );
    }
    // Both events may be over.
    if destination_flag(stages, crate::runtime_state_key!(b"writableFinished"))
        || destination_flag(stages, crate::runtime_state_key!(b"destroyed"))
    {
        crate::timer::js_set_immediate_callback(raw_ptr_from_value(check.get_nanbox_f64()) as i64);
    }
}
