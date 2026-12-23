//! `stream.compose()`: one Duplex over a live pipeline of its stages, as
//! node's `compose` builds it. Writes go to the first stage, reads come from
//! the last one, and both follow the stages' own backpressure.
use super::*;
use crate::closure::{js_closure_get_capture_f64, ClosureHeader, JsThis};
use crate::gc::{RuntimeHandle, RuntimeHandleScope};

// The composed Duplex and what its callbacks share, a GC array that every one
// of them captures.
pub(super) const COMPOSITE: u32 = 0;
pub(super) const HEAD: u32 = 1;
pub(super) const TAIL: u32 = 2;
/// The callback of a write that waits for the first stage's `'drain'`.
const ON_DRAIN: u32 = 3;
/// `_final`'s callback, until the last stage is done.
const ON_FINISH: u32 = 4;
/// `_destroy`'s callback, until the pipeline has settled.
const ON_CLOSE: u32 = 5;
/// The pipeline's callback ran.
const SETTLED: u32 = 6;
/// The last stage emitted `'end'`.
const TAIL_ENDED: u32 = 7;
/// `_read` ran since the last chunk was handed over.
const READ_WANTED: u32 = 8;
const STATE_LEN: u32 = 9;

const UNDEFINED: f64 = f64::from_bits(TAG_UNDEFINED);

/// The state array a callback captured, rooted.
fn captured_state<'s>(
    scope: &'s RuntimeHandleScope,
    closure: *const ClosureHeader,
) -> RuntimeHandle<'s> {
    scope.root_nanbox_f64(js_closure_get_capture_f64(closure, 0))
}

fn is_set(state: &RuntimeHandle<'_>, slot: u32) -> bool {
    rooted_array_at(state, slot).to_bits() == TAG_TRUE
}

fn set(state: &RuntimeHandle<'_>, slot: u32, on: bool) {
    let value = if on { TAG_TRUE } else { TAG_FALSE };
    rooted_array_set(state, slot, f64::from_bits(value));
}

/// Call the callback `slot` holds, at most once.
fn call_held(state: &RuntimeHandle<'_>, slot: u32, args: &[f64]) {
    let callback = rooted_array_at(state, slot);
    if is_callable_value(callback) {
        rooted_array_set(state, slot, UNDEFINED);
        call_listener_args(rooted_array_at(state, COMPOSITE), callback, args);
    }
}

/// An error argument that is neither `null` nor `undefined`.
fn is_given(err: f64) -> bool {
    !matches!(err.to_bits(), TAG_NULL | TAG_UNDEFINED)
}

fn has_readable_side(stream: f64) -> bool {
    get_hidden_value(stream, hidden_readable_flag_key()).is_some()
}

/// `_final` is done once the pipeline is and the last stage was read out.
fn finish_when_done(state: &RuntimeHandle<'_>) {
    let read_out = is_set(state, TAIL_ENDED) || !has_readable_side(rooted_array_at(state, TAIL));
    if is_set(state, SETTLED) && read_out {
        call_held(state, ON_FINISH, &[]);
    }
}

extern "C" fn composed_write(
    closure: *const ClosureHeader,
    _this: JsThis,
    chunk: f64,
    encoding: f64,
    cb: f64,
) -> f64 {
    let scope = RuntimeHandleScope::new();
    let state = captured_state(&scope, closure);
    let [chunk, encoding, cb] = [chunk, encoding, cb].map(|v| scope.root_nanbox_f64(v));
    rooted_array_set(&state, ON_DRAIN, cb.get_nanbox_f64());
    let text = JSValue::from_bits(chunk.get_nanbox_f64().to_bits()).is_any_string();
    let more = write_writable_chunk(
        rooted_array_at(&state, HEAD),
        chunk.get_nanbox_f64(),
        if text {
            encoding.get_nanbox_f64()
        } else {
            UNDEFINED
        },
        UNDEFINED,
    );
    if more.to_bits() != TAG_FALSE {
        call_held(&state, ON_DRAIN, &[]);
    }
    UNDEFINED
}

extern "C" fn composed_head_drain(closure: *const ClosureHeader, _this: JsThis) -> f64 {
    let scope = RuntimeHandleScope::new();
    call_held(&captured_state(&scope, closure), ON_DRAIN, &[]);
    UNDEFINED
}

extern "C" fn composed_final(closure: *const ClosureHeader, _this: JsThis, cb: f64) -> f64 {
    let scope = RuntimeHandleScope::new();
    let state = captured_state(&scope, closure);
    rooted_array_set(&state, ON_FINISH, cb);
    finish_stream_with_args(
        rooted_array_at(&state, HEAD),
        UNDEFINED,
        UNDEFINED,
        UNDEFINED,
    );
    finish_when_done(&state);
    UNDEFINED
}

extern "C" fn composed_read(closure: *const ClosureHeader, _this: JsThis, _size: f64) -> f64 {
    let scope = RuntimeHandleScope::new();
    let state = captured_state(&scope, closure);
    set(&state, READ_WANTED, true);
    if !readable_is_flowing(rooted_array_at(&state, TAIL)) {
        resume_readable_stream(rooted_array_at(&state, TAIL));
    }
    UNDEFINED
}

extern "C" fn composed_tail_data(closure: *const ClosureHeader, _this: JsThis, chunk: f64) -> f64 {
    let scope = RuntimeHandleScope::new();
    let state = captured_state(&scope, closure);
    let chunk = scope.root_nanbox_f64(chunk);
    set(&state, READ_WANTED, false);
    let more = push_chunk(rooted_array_at(&state, COMPOSITE), chunk.get_nanbox_f64());
    // A reader that took the chunk at once can have asked for the next one.
    if more.to_bits() == TAG_FALSE && !is_set(&state, READ_WANTED) {
        pause_readable_stream(rooted_array_at(&state, TAIL));
    }
    UNDEFINED
}

extern "C" fn composed_tail_end(closure: *const ClosureHeader, _this: JsThis) -> f64 {
    let scope = RuntimeHandleScope::new();
    let state = captured_state(&scope, closure);
    set(&state, TAIL_ENDED, true);
    push_chunk(rooted_array_at(&state, COMPOSITE), f64::from_bits(TAG_NULL));
    finish_when_done(&state);
    UNDEFINED
}

/// The callback of the pipeline over the stages.
extern "C" fn composed_settled(closure: *const ClosureHeader, _this: JsThis, err: f64) -> f64 {
    let scope = RuntimeHandleScope::new();
    let state = captured_state(&scope, closure);
    if is_set(&state, SETTLED) {
        return UNDEFINED;
    }
    set(&state, SETTLED, true);
    if is_callable_value(rooted_array_at(&state, ON_CLOSE)) {
        call_held(&state, ON_CLOSE, &[err]);
    } else if is_given(err) {
        destroy_stream(rooted_array_at(&state, COMPOSITE), err);
    } else {
        finish_when_done(&state);
    }
    UNDEFINED
}

/// Destroying the composed stream before its pipeline is done destroys the
/// stages, and closes the stream once they are.
extern "C" fn composed_destroy(
    closure: *const ClosureHeader,
    _this: JsThis,
    err: f64,
    cb: f64,
) -> f64 {
    let scope = RuntimeHandleScope::new();
    let state = captured_state(&scope, closure);
    let err = scope.root_nanbox_f64(err);
    let cb = scope.root_nanbox_f64(cb);
    rooted_array_set(&state, ON_DRAIN, UNDEFINED);
    rooted_array_set(&state, ON_FINISH, UNDEFINED);
    if !is_set(&state, SETTLED) {
        let composite = rooted_array_at(&state, COMPOSITE);
        let listened = stream_listener_count_for_event(composite, literal_string_value(b"error"));
        // node reports an AbortError when no error is given. Without a listener
        // that would end a program whose loop over the stream just stopped
        // early, so then the stream closes in silence.
        let silent = !is_given(err.get_nanbox_f64()) && listened == 0;
        let reason = scope.root_nanbox_f64(err.get_nanbox_f64());
        if !is_given(err.get_nanbox_f64()) {
            reason.set_nanbox_f64(crate::event_target_hook_slots::js_abort_error_value());
        }
        if !silent {
            err.set_nanbox_f64(reason.get_nanbox_f64());
        }
        // A last stage that is gone already reports nothing more.
        let waits = !silent && !stream_destroyed(rooted_array_at(&state, TAIL));
        if waits {
            rooted_array_set(&state, ON_CLOSE, cb.get_nanbox_f64());
        } else {
            set(&state, SETTLED, true);
        }
        destroy_pipeline_stage(rooted_array_at(&state, TAIL), reason.get_nanbox_f64());
        if waits {
            return UNDEFINED;
        }
    }
    call_listener_args(
        rooted_array_at(&state, COMPOSITE),
        cb.get_nanbox_f64(),
        &[err.get_nanbox_f64()],
    );
    UNDEFINED
}

/// An options object field holding a new closure over the state.
fn option_callback(
    options: &RuntimeHandle<'_>,
    state: &RuntimeHandle<'_>,
    key: crate::runtime_state_key::NamedStateKey,
    func: *const crate::closure::JsFunctionInfo,
) {
    let scope = RuntimeHandleScope::new();
    let callback = rooted_closure(&scope, func, &[state]);
    key.write_value(options.get_nanbox_f64(), callback.get_nanbox_f64());
}

fn option_flag(
    options: &RuntimeHandle<'_>,
    key: crate::runtime_state_key::NamedStateKey,
    on: bool,
) {
    let value = if on { TAG_TRUE } else { TAG_FALSE };
    key.write_value(options.get_nanbox_f64(), f64::from_bits(value));
}

fn new_options<'s>(scope: &'s RuntimeHandleScope, fields: u32) -> RuntimeHandle<'s> {
    let options = crate::object::js_object_alloc_plain(fields);
    scope.root_nanbox_f64(box_pointer(options.cast()))
}

fn passthrough(object_mode: bool) -> f64 {
    let scope = RuntimeHandleScope::new();
    let options = new_options(&scope, 1);
    option_flag(
        &options,
        crate::runtime_state_key!(b"objectMode"),
        object_mode,
    );
    js_node_stream_passthrough_new(options.get_nanbox_f64())
}

fn listen(
    stream: f64,
    event: &'static [u8],
    state: &RuntimeHandle<'_>,
    func: *const crate::closure::JsFunctionInfo,
) {
    let scope = RuntimeHandleScope::new();
    let stream = scope.root_nanbox_f64(stream);
    let listener = rooted_closure(&scope, func, &[state]);
    add_stream_listener_for_event(
        stream.get_nanbox_f64(),
        literal_string_value(event),
        listener.get_nanbox_f64(),
    );
}

/// node's checks: every stage but the last is readable, and every one but the
/// first is writable. Functions are neither and always fit.
fn check_stage(stage: &RuntimeHandle<'_>, index: usize, last: usize) {
    if is_callable_value(stage.get_nanbox_f64()) || is_method_stream(stage.get_nanbox_f64()) {
        return;
    }
    if !is_pipeline_stream(stage.get_nanbox_f64()) {
        if index > 0 || is_non_iterable_primitive_for_readable_from(stage.get_nanbox_f64()) {
            throw_pipeline_invalid_body(stage.get_nanbox_f64());
        }
        return;
    }
    let reason = if index < last && !has_readable_side(stage.get_nanbox_f64()) {
        "must be readable"
    } else if index > 0
        && get_hidden_value(stage.get_nanbox_f64(), hidden_writable_flag_key()).is_none()
        && !is_fs_write_stream(stage.get_nanbox_f64())
    {
        "must be writable"
    } else {
        return;
    };
    crate::validators::throw_invalid_arg_value_inspected(
        &format!("streams[{index}]"),
        reason,
        stage.get_nanbox_f64(),
    )
}

/// The stages as the pipeline runs them. A function at either end gets a
/// PassThrough beside it, to write to or to read from.
fn pipeline_stages<'s>(
    scope: &'s RuntimeHandleScope,
    args: &[RuntimeHandle<'_>],
) -> RuntimeHandle<'s> {
    let stages = rooted_empty_array(scope);
    let first = &args[0];
    let is_stream =
        is_pipeline_stream(first.get_nanbox_f64()) || is_method_stream(first.get_nanbox_f64());
    let mut rest = args;
    if is_callable_value(first.get_nanbox_f64()) {
        rooted_array_push(&stages, passthrough(true));
    } else if !is_stream {
        allocation_point();
        rooted_array_push(
            &stages,
            js_node_stream_readable_from(first.get_nanbox_f64()),
        );
        rest = &args[1..];
    } else if args.len() == 1
        && !has_readable_side(first.get_nanbox_f64())
        && !is_method_stream(first.get_nanbox_f64())
    {
        // A sink alone.
        let object_mode =
            has_truthy_hidden(first.get_nanbox_f64(), hidden_writable_object_mode_key());
        rooted_array_push(&stages, passthrough(object_mode));
    }
    for stage in rest {
        rooted_array_push(&stages, stage.get_nanbox_f64());
    }
    let last = rooted_array_at(&stages, rooted_array_len(&stages) - 1);
    if is_callable_value(last) {
        rooted_array_push(&stages, passthrough(true));
    } else if rooted_array_len(&stages) == 1 {
        // A source alone. Its errors reach the composed stream as well.
        let object_mode = readable_object_mode(last);
        rooted_array_push(&stages, passthrough(object_mode));
    }
    stages
}

pub(super) fn build_node_stream_compose(args: Vec<f64>) -> f64 {
    if args.is_empty() {
        throw_pipeline_missing_streams();
    }
    let scope = RuntimeHandleScope::new();
    let args = scope.root_nanbox_f64_slice(&args);
    for (index, arg) in args.iter().enumerate() {
        ensure_lazy_stream(arg.get_nanbox_f64());
        check_stage(arg, index, args.len() - 1);
    }
    let only = args[0].get_nanbox_f64();
    if args.len() == 1
        && has_readable_side(only)
        && get_hidden_value(only, hidden_writable_flag_key()).is_some()
    {
        return only;
    }
    let stages = pipeline_stages(&scope, &args);
    let head = scope.root_nanbox_f64(rooted_array_at(&stages, 0));
    let tail = scope.root_nanbox_f64(rooted_array_at(&stages, rooted_array_len(&stages) - 1));
    let writable = get_hidden_value(head.get_nanbox_f64(), hidden_writable_flag_key()).is_some()
        && crate::runtime_state_key!(b"writable")
            .read_value(head.get_nanbox_f64())
            .to_bits()
            == TAG_TRUE;
    let readable = has_readable_side(tail.get_nanbox_f64());

    let state = rooted_empty_array(&scope);
    for _ in 0..STATE_LEN {
        rooted_array_push(&state, UNDEFINED);
    }
    rooted_array_set(&state, HEAD, head.get_nanbox_f64());
    rooted_array_set(&state, TAIL, tail.get_nanbox_f64());

    let options = new_options(&scope, 8);
    option_flag(
        &options,
        crate::runtime_state_key!(b"writableObjectMode"),
        has_truthy_hidden(head.get_nanbox_f64(), hidden_writable_object_mode_key()),
    );
    option_flag(
        &options,
        crate::runtime_state_key!(b"readableObjectMode"),
        readable && readable_object_mode(tail.get_nanbox_f64()),
    );
    option_flag(&options, crate::runtime_state_key!(b"writable"), writable);
    option_flag(&options, crate::runtime_state_key!(b"readable"), readable);
    if writable {
        option_callback(
            &options,
            &state,
            crate::runtime_state_key!(b"write"),
            crate::fn_info!(composed_write, 3; with_declared(3)),
        );
        option_callback(
            &options,
            &state,
            crate::runtime_state_key!(b"final"),
            crate::fn_info!(composed_final, 1; with_declared(1)),
        );
    }
    if readable {
        option_callback(
            &options,
            &state,
            crate::runtime_state_key!(b"read"),
            crate::fn_info!(composed_read, 1; with_declared(1)),
        );
    }
    option_callback(
        &options,
        &state,
        crate::runtime_state_key!(b"destroy"),
        crate::fn_info!(composed_destroy, 2; with_declared(2)),
    );
    let composite = scope.root_nanbox_f64(js_node_stream_duplex_new(options.get_nanbox_f64()));
    rooted_array_set(&state, COMPOSITE, composite.get_nanbox_f64());

    if writable {
        listen(
            head.get_nanbox_f64(),
            b"drain",
            &state,
            crate::fn_info!(composed_head_drain, 0; with_declared(0)),
        );
    }
    if readable {
        // Nothing leaves the last stage before the first `_read`.
        set_readable_flowing(tail.get_nanbox_f64(), f64::from_bits(TAG_FALSE));
        listen(
            tail.get_nanbox_f64(),
            b"data",
            &state,
            crate::fn_info!(composed_tail_data, 1; with_declared(1)),
        );
        listen(
            tail.get_nanbox_f64(),
            b"end",
            &state,
            crate::fn_info!(composed_tail_end, 0; with_declared(0)),
        );
    }

    let settled = rooted_closure(
        &scope,
        crate::fn_info!(composed_settled, 1; with_declared(1)),
        &[&state],
    );
    let options = PipelineOptions {
        end_final: true,
        signal: None,
    };
    // Starting the stages runs their `_read`, which can throw.
    if let Err(err) = catch_pipeline_throw(|| run_live_pipeline(&stages, &settled, options)) {
        fail_collected_pipeline(&stages, &settled, err);
    }
    composite.get_nanbox_f64()
}
