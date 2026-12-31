//! The steps of a flow of objects, each with one look at the state of its
//! stream ([`Look`]) between two calls that can run code of the program.
//!
//! A step here does what the general functions do for the state that nearly
//! every object meets: object mode, no error, nothing corked, no write in
//! flight, no write callback. It decides that before it changes anything, and
//! answers `None` or `false` otherwise; the general function then runs.
use super::event_emitter::Unheard;
use super::state_record::{Data, Look};
use super::*;
use crate::array::ArrayHeader;
use crate::gc::{RuntimeHandle, RuntimeHandleScope};
use crate::object::runtime_layouts::{
    self as rl, duplex_slot, emitter_slot, readable_slot, writable_slot,
};

/// Whether the layouts also answer what the general functions look up by name
/// for each object (`write`, `_write`, `_read`, `onwrite`, the listeners).
pub(super) const GLUE: bool = false;

const UNDEFINED: f64 = f64::from_bits(TAG_UNDEFINED);
static NO_DATA_LISTENER: Unheard = Unheard::new();
static NO_READABLE_LISTENER: Unheard = Unheard::new();

#[inline(always)]
fn any<const N: usize>(look: Look, flags: [Slot; N]) -> bool {
    flags.into_iter().any(|flag| look.on(flag))
}

#[inline(always)]
fn boolean(value: bool) -> f64 {
    f64::from_bits(if value { TAG_TRUE } else { TAG_FALSE })
}

/// The live array that `bits` names.
#[inline(always)]
fn list(bits: u64) -> Option<*mut ArrayHeader> {
    let header = crate::value::addr_class::pointer_value_header(bits)?;
    (crate::gc_type_is_array!(header.obj_type)
        && header.gc_flags & crate::gc::GC_FLAG_FORWARDED == 0)
        .then_some((bits & crate::value::POINTER_MASK) as *mut ArrayHeader)
}

/// The number of chunks in a list, 0 for one that was never made.
#[inline(always)]
fn count(bits: u64) -> Option<u32> {
    if bits == TAG_UNDEFINED {
        return Some(0);
    }
    // SAFETY: a live array.
    list(bits).map(|list| unsafe { (*list).length })
}

/// Does the layout say that nobody listens for the event of `memo`?
#[inline(always)]
fn unheard(look: Look, memo: &Unheard, event: &'static [u8]) -> bool {
    // SAFETY: the callers found the stream on its instance layout.
    GLUE && memo.is_sure(unsafe { look.own(emitter_slot::EVENTS) }, event)
}

// ─── Writable ────────────────────────────────────────────────────────────────

/// `dest.write(chunk)` from a pipe: node's `_write`, `writeOrBuffer` and
/// `doWrite` for an object that is written at once.
pub(super) fn write_object(dest: &RuntimeHandle<'_>, chunk: &RuntimeHandle<'_>) -> Option<f64> {
    if chunk.get_nanbox_u64() == TAG_NULL {
        return None;
    }
    let look = Look::at(dest.get_nanbox_f64())?;
    // First, for the streams of bytes.
    if !look.on(Slot::WritableObjectMode) {
        return None;
    }
    let state = look.data(false)?;
    if !look.given(Slot::WritableFlag)
        || any(
            look,
            [
                Slot::WritableEnded,
                Slot::TransformEndPending,
                Slot::TransformFinishing,
                Slot::Destroyed,
                Slot::WritableWriting,
                Slot::ConstructPending,
            ],
        )
        || look.given(Slot::DestroyError)
        || look.given(Slot::ReadableError)
        || state.number(StateData::WritableCorked)? != 0.0
    {
        return None;
    }
    let length = state.number(StateData::WritableLength)?;
    state.number(StateData::WritableHwm)?;
    let transform = any(look, [Slot::TransformFlag, Slot::TransformPassThrough])
        || look.given(Slot::TransformCallback)
        || look.given(Slot::TransformFlush);
    if transform {
        let readable = look.data(true)?;
        let before = readable.number(StateData::ReadableBuffered)?;
        let through = look.on(Slot::TransformPassThrough);
        if !through && !look.given(Slot::TransformCallback) {
            return None;
        }
        begin_write(look, state, length);
        if through {
            let (stream, chunk) = (dest.get_nanbox_f64(), chunk.get_nanbox_f64());
            write_state::transform_write_done(stream, 1.0, UNDEFINED, before, chunk);
        } else {
            call_transform(dest, chunk, before);
        }
    } else {
        let (write, onwrite) = sink(dest, look, state)?;
        // The names were read by code that can move the stream.
        let look = Look::at(dest.get_nanbox_f64())?;
        let state = look.data(false)?;
        begin_write(look, state, length);
        state.set_number(StateData::WritableWriteLen, 1.0);
        look.flag(Slot::WritableWriteCallback, TAG_UNDEFINED);
        let args = [chunk.get_nanbox_f64(), UNDEFINED, onwrite];
        call(write, dest.get_nanbox_f64(), &args);
        let echoes = Look::at(dest.get_nanbox_f64())
            .is_none_or(|look| !look.on(Slot::WritableCustomSink) && look.on(Slot::ReadableFlag));
        if echoes {
            emit_writable_chunk(dest.get_nanbox_f64(), chunk.get_nanbox_f64());
        }
    }
    Some(end_write(dest.get_nanbox_f64()))
}

#[inline(always)]
fn begin_write(look: Look, state: Data, length: f64) {
    state.set_number(StateData::WritableLength, length + 1.0);
    look.flag(Slot::WritableWriting, TAG_TRUE);
    look.flag(Slot::WritableSync, TAG_TRUE);
}

/// What `write()` answers, after `_write` returned.
#[inline(always)]
fn end_write(stream: f64) -> f64 {
    let state = Look::at(stream).and_then(|look| Some((look, look.data(false)?)));
    let numbers = state.and_then(|(look, state)| {
        let length = state.number(StateData::WritableLength)?;
        Some((look, length, state.number(StateData::WritableHwm)?))
    });
    let Some((look, length, limit)) = numbers else {
        write_state::set_writable_sync(stream, false);
        let answer = writable_backpressure_return(stream);
        let failed = writable_destroyed(stream)
            || get_hidden_value(stream, hidden_error_key()).is_some()
            || get_hidden_value(stream, Slot::DestroyError).is_some();
        return if failed { boolean(false) } else { answer };
    };
    look.flag(Slot::WritableSync, TAG_FALSE);
    let room = length < limit || length == 0.0;
    if !room {
        look.flag(Slot::WritableNeedDrain, TAG_TRUE);
    }
    let failed = look.on(Slot::Destroyed)
        || look.given(Slot::ReadableError)
        || look.given(Slot::DestroyError);
    boolean(room && !failed)
}

#[inline(always)]
fn call(function: f64, this: f64, args: &[f64]) {
    // SAFETY: live values, read after the last call that can collect.
    unsafe {
        crate::closure::native_call_value_this(
            function,
            crate::closure::JsThis::from_f64(this),
            args.as_ptr(),
            args.len(),
        );
    }
}

fn call_transform(stream: &RuntimeHandle<'_>, chunk: &RuntimeHandle<'_>, before: f64) {
    let done = js_closure_alloc(
        crate::fn_info!(transform_done_callback, 2; with_declared(2)),
        2,
    );
    js_closure_set_capture_f64(done, 0, stream.get_nanbox_f64());
    crate::closure::closure_set_capture_word(done, 1, before.to_bits() as i64);
    let done = box_pointer(done as *const u8);
    let transform = transform_hidden_callback(stream.get_nanbox_f64()).unwrap_or(UNDEFINED);
    let args = [chunk.get_nanbox_f64(), UNDEFINED, done];
    call(transform, stream.get_nanbox_f64(), &args);
}

/// `write_state::transform_write_callback` for a write without a callback.
extern "C" fn transform_done_callback(
    closure: *const ClosureHeader,
    _this: crate::closure::JsThis,
    err: f64,
    value: f64,
) -> f64 {
    let stream = js_closure_get_capture_f64(closure, 0);
    let before = js_closure_get_capture_f64(closure, 1);
    if err.to_bits() != TAG_UNDEFINED && err.to_bits() != TAG_NULL {
        write_state::complete_writable_write(stream, 1.0, UNDEFINED, err);
    } else {
        write_state::transform_write_done(stream, 1.0, UNDEFINED, before, value);
    }
    UNDEFINED
}

/// The `_write` of a Writable and its `onwrite`.
#[inline(always)]
fn sink(dest: &RuntimeHandle<'_>, look: Look, state: Data) -> Option<(f64, f64)> {
    if GLUE {
        // SAFETY: a stream on its instance layout, whose word says which.
        let own = unsafe {
            let writable = (*look.object).parent_class_id == rl::WRITABLE::WORD;
            look.own(if writable {
                writable_slot::WRITE
            } else {
                duplex_slot::WRITE
            })
        };
        // The option of the constructor, still in place.
        if own == look.bits(Slot::WritableWrite) && is_callable_value(f64::from_bits(own)) {
            let onwrite = state.slot(super::state_view::ONWRITE_SLOT);
            return Some((f64::from_bits(own), f64::from_bits(onwrite)));
        }
        return None;
    }
    let scope = RuntimeHandleScope::new();
    let own = crate::runtime_state_key!(b"_write").read_value(dest.get_nanbox_f64());
    let write = scope.root_nanbox_f64(own);
    if user_hook_value(write.get_nanbox_f64()).is_none() {
        write.set_nanbox_f64(writable_hidden_write(dest.get_nanbox_f64())?);
    }
    if !is_callable_value(write.get_nanbox_f64()) {
        return None;
    }
    let view = crate::runtime_state_key!(b"_writableState").read_value(dest.get_nanbox_f64());
    let onwrite = crate::runtime_state_key!(b"onwrite").read_value(view);
    Some((write.get_nanbox_f64(), onwrite))
}

/// node's `onwrite(err)`, as the callback given to `_write`.
#[inline]
pub(super) fn onwrite(stream: f64, err: f64) -> bool {
    let Some(look) = Look::at(stream) else {
        return false;
    };
    if !look.on(Slot::WritableObjectMode) {
        return false;
    }
    let one = look
        .data(false)
        .and_then(|state| state.number(StateData::WritableWriteLen))
        .is_some_and(|length| length == 1.0);
    one && !look.given(Slot::WritableWriteCallback) && complete(stream, err)
}

/// node's `onwrite`: a write of one object without a callback completed, in
/// the call of `_write`, and the job behind such writes is queued already.
#[inline]
pub(super) fn complete(stream: f64, err: f64) -> bool {
    if err.to_bits() != TAG_UNDEFINED && err.to_bits() != TAG_NULL {
        return false;
    }
    let Some(look) = Look::at(stream) else {
        return false;
    };
    let Some(state) = look.data(false) else {
        return false;
    };
    if !look.on(Slot::WritableSync)
        || !look.on(Slot::WritableObjectMode)
        || !look.on(Slot::AfterWriteQueued)
        || count(look.bits(Slot::WritableBuffered)) != Some(0)
    {
        return false;
    }
    let Some(length) = state.number(StateData::WritableLength) else {
        return false;
    };
    look.flag(Slot::WritableWriting, TAG_FALSE);
    state.set_number(StateData::WritableLength, length - 1.0);
    state.set_number(StateData::WritableWriteLen, 0.0);
    // The callback can be a pointer that a running mark has to see.
    look.flag(Slot::WritableWriteCallback, TAG_UNDEFINED);
    true
}

/// The end of a Transform's `_write`, after its value was pushed: completes
/// the write unless the readable side is full or ended.
#[inline]
pub(super) fn transform_wrote(stream: f64, before: f64) -> bool {
    let fits = Look::at(stream).is_some_and(|look| {
        let Some(state) = look.data(true) else {
            return false;
        };
        let numbers = (
            state.number(StateData::ReadableBuffered),
            state.number(StateData::ReadableHwm),
        );
        let (Some(length), Some(limit)) = numbers else {
            return false;
        };
        !look.on(Slot::ReadableEnded)
            && (look.on(Slot::Ended) || before == length || length < limit)
    });
    fits && complete(stream, UNDEFINED)
}

// ─── Readable ────────────────────────────────────────────────────────────────

/// The state of a readable side that delivers objects: nothing ended, failed,
/// decoded or waited for.
#[inline(always)]
fn delivers(look: Look) -> bool {
    look.on(Slot::ReadableObjectMode)
        && !look.given(Slot::ReadableSideFlags)
        && !look.given(Slot::SourceRead)
        && !any(
            look,
            [
                Slot::Destroyed,
                Slot::CloseEmitted,
                Slot::Ended,
                Slot::ConstructPending,
            ],
        )
        && !JSValue::from_bits(look.bits(Slot::ReadableEncoding)).is_any_string()
        && matches!(
            look.bits(Slot::ReadableReadInvoked),
            TAG_UNDEFINED | TAG_TRUE
        )
}

/// `stream.push(chunk)` of an object: node's `addChunk`, then `maybeReadMore`.
pub(super) fn push_object(stream: f64, chunk: f64) -> Option<f64> {
    if chunk.to_bits() == TAG_NULL {
        return None;
    }
    let look = Look::at(stream)?;
    if !delivers(look) {
        return None;
    }
    let state = look.data(true)?;
    let length = state.number(StateData::ReadableBuffered)?;
    let limit = state.number(StateData::ReadableHwm)?;
    let waiting = count(look.bits(Slot::ReadablePending))?;
    let held = count(state.bits(StateData::ReadableChunks))?;
    // `should_defer_initial_data_emit` asks more only of a stream that has no
    // writable side. A Transform behind a source that flows in one tick has its
    // own resume waiting all that time.
    if look.on(Slot::ReadableResumeScheduled) && !look.given(Slot::WritableFlag) {
        return None;
    }
    let flowing = look.bits(Slot::ReadableFlowing) == TAG_TRUE;
    let live = flowing && !look.on(Slot::ReadableSync) && waiting == 0;
    if live && (length != 0.0 || held != 0) {
        return None;
    }
    let answered = look.bits(Slot::ReadableReadInvoked) == TAG_TRUE;
    if answered {
        look.flag(Slot::ReadableReadInvoked, TAG_UNDEFINED);
    }
    look.flag(Slot::ReadableLivePush, TAG_TRUE);
    let scope = RuntimeHandleScope::new();
    let stream = scope.root_nanbox_f64(stream);
    let chunk = scope.root_nanbox_f64(chunk);
    let unread = unheard(look, &NO_READABLE_LISTENER, b"readable");
    if live {
        if !unread {
            queue_readable_event(stream.get_nanbox_f64());
        }
        emit_object(&stream, &chunk);
    } else {
        state.set_number(StateData::ReadableBuffered, length + 1.0);
        push_readable_buffered_chunk(stream.get_nanbox_f64(), chunk.get_nanbox_f64());
        if !unread {
            queue_readable_event(stream.get_nanbox_f64());
        }
        buffer_pending_readable_chunk(stream.get_nanbox_f64(), chunk.get_nanbox_f64());
        if flowing {
            read_more::schedule_flow(stream.get_nanbox_f64());
        }
    }
    let busy = Look::at(stream.get_nanbox_f64()).is_some_and(|look| {
        look.bits(Slot::ReadableReadInvoked) == TAG_TRUE
            || any(look, [Slot::ReadableReadingMore, Slot::ConstructPending])
    });
    if !busy {
        maybe_read_more(stream.get_nanbox_f64(), answered);
    }
    // `limit` is read again as the general path does: `_write` ran.
    let limit = if live {
        read_more::high_water_mark(stream.get_nanbox_f64())
    } else {
        limit
    };
    Some(boolean(length + 1.0 < limit))
}

/// Hand an object out: `emit_readable_data` for a side that delivers.
fn emit_object(stream: &RuntimeHandle<'_>, chunk: &RuntimeHandle<'_>) {
    let Some(look) = Look::at(stream.get_nanbox_f64()) else {
        return emit_readable_data(stream.get_nanbox_f64(), chunk.get_nanbox_f64());
    };
    if look.bits(Slot::Disturbed) != TAG_TRUE {
        mark_disturbed(stream.get_nanbox_f64());
    }
    let pipes_first = look.bits(Slot::PipesBeforeData) == TAG_TRUE;
    if !GLUE || !pipe_object(stream, chunk, look, pipes_first) {
        hand_out(stream, chunk, pipes_first);
    }
}

/// `hand_out` for one destination and no 'data' listener.
#[inline(always)]
fn pipe_object(
    stream: &RuntimeHandle<'_>,
    chunk: &RuntimeHandle<'_>,
    look: Look,
    pipes_first: bool,
) -> bool {
    let Some(pipes) = look
        .data(true)
        .and_then(|state| list(state.bits(StateData::Pipes)))
    else {
        return false;
    };
    // SAFETY: a live array of the runtime.
    if unsafe { (*pipes).length } != 1 || !unheard(look, &NO_DATA_LISTENER, b"data") {
        return false;
    }
    let scope = RuntimeHandleScope::new();
    let dest = scope.root_nanbox_f64(crate::array::js_array_get_f64(pipes, 0));
    let Some(room) = write_object(&dest, chunk) else {
        return false;
    };
    if room.to_bits() == TAG_FALSE {
        pause_until_drained(stream, &dest);
    }
    // The write can have added a listener.
    let still = Look::at(stream.get_nanbox_f64())
        .is_some_and(|look| look.data(true).is_some() && unheard(look, &NO_DATA_LISTENER, b"data"));
    if pipes_first && !still {
        let event = literal_string_value(b"data");
        let _ = emit_stream_event(stream.get_nanbox_f64(), event, &[chunk.get_nanbox_f64()]);
    }
    true
}

/// How far [`flow_object`] came with one turn of `flow_buffered`'s loop.
pub(super) enum Turn {
    /// Nowhere: the general turn runs.
    General,
    /// `_read` was asked for more; the rest of the general turn runs.
    Read,
    /// The head of the buffer went out.
    Done,
}

/// One turn of node's `flow()`: `read()`, which asks `_read` for more first,
/// and the chunk goes out.
pub(super) fn flow_object(
    stream: &RuntimeHandle<'_>,
    chunk: &RuntimeHandle<'_>,
    has_hook: impl FnOnce(f64) -> bool,
) -> Turn {
    let ready = |look: Look| {
        if !delivers(look) {
            return None;
        }
        let state = look.data(true)?;
        (look.bits(Slot::ReadableFlowing) == TAG_TRUE
            && count(look.bits(Slot::ReadablePending))? > 0
            && count(state.bits(StateData::ReadableChunks))? > 0)
            .then_some(state)
    };
    let mut turn = Turn::General;
    let look = Look::at(stream.get_nanbox_f64());
    let Some((mut look, mut state)) = look.and_then(|look| Some((look, ready(look)?))) else {
        return turn;
    };
    if look.bits(Slot::ReadableReadInvoked) != TAG_TRUE {
        let numbers = (
            state.number(StateData::ReadableBuffered),
            state.number(StateData::ReadableHwm),
        );
        let (Some(length), Some(limit)) = numbers else {
            return turn;
        };
        if length == 0.0 || length - 1.0 < limit {
            if has_hook(stream.get_nanbox_f64()) && !ask_for_more(stream, limit) {
                return turn;
            }
            turn = Turn::Read;
            let again = Look::at(stream.get_nanbox_f64());
            let Some(again) = again.and_then(|look| Some((look, ready(look)?))) else {
                return turn;
            };
            (look, state) = again;
        }
    }
    let lists = (
        list(look.bits(Slot::ReadablePending)),
        list(state.bits(StateData::ReadableChunks)),
    );
    let ((Some(pending), Some(chunks)), Some(length)) =
        (lists, state.number(StateData::ReadableBuffered))
    else {
        return turn;
    };
    if std::ptr::eq(pending, chunks) {
        return turn;
    }
    chunk.set_nanbox_f64(crate::array::js_array_shift_f64(pending));
    crate::array::js_array_shift_f64(chunks);
    // SAFETY: a live array of the runtime; a shift does not collect.
    let left = if unsafe { (*chunks).length } == 0 {
        0.0
    } else {
        (length - 1.0).max(0.0)
    };
    state.set_number(StateData::ReadableBuffered, left);
    emit_object(stream, chunk);
    Turn::Done
}

/// `invoke_read_once` for a side that [`delivers`]. False when nothing was
/// called.
#[inline(always)]
fn ask_for_more(stream: &RuntimeHandle<'_>, limit: f64) -> bool {
    let own = GLUE
        .then(|| Look::at(stream.get_nanbox_f64()))
        .flatten()
        // SAFETY: a stream on its instance layout; every readable one has it.
        .map(|look| f64::from_bits(unsafe { look.own(readable_slot::READ) }))
        .filter(|read| is_callable_value(*read));
    let Some(read) = own.or_else(|| resolve_read_callback(stream.get_nanbox_f64())) else {
        return false;
    };
    let Some(look) = Look::at(stream.get_nanbox_f64()) else {
        return false;
    };
    look.flag(Slot::ReadableReadInvoked, TAG_TRUE);
    look.flag(Slot::ReadableSync, TAG_TRUE);
    call_read(stream, read, limit);
    true
}
