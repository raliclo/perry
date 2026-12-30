//! `Timeout.refresh()` of a timer that has fired.
//!
//! Node's `Timeout` keeps its callback, arguments and delay for as long as the
//! object lives, so `refresh()` starts it again whenever it is called: inside
//! the timer's own callback or long after it. Perry's queue entry holds those
//! values and is gone once the timer fires, so a fired timer leaves them on its
//! handle: an array `[callback, delay, ...args]` in the handle's traced
//! `ObjectMeta::boxed_primitive` word. It lives and moves with the handle, and
//! dies with it. `clearTimeout`/`close` drop it, as node sets `_onTimeout` to
//! null, and a refresh moves the values back into a queue entry.

use super::handle_object::{handle_has_ref, set_timeout_id, timer_state_ptr};
use super::*;
use crate::async_hook_slots::AsyncResourceIds;

/// The handle's metadata record, if `handle` is a `Timeout`.
fn timeout_meta(handle: f64) -> Option<*mut crate::object::ObjectMeta> {
    match timer_handle_parts(handle)? {
        (_, true) => None,
        (_, false) => timer_state_ptr(handle),
    }
}

/// Store `bits` in the word that keeps a fired timer's values.
unsafe fn store_kept(meta: *mut crate::object::ObjectMeta, bits: u64) {
    crate::gc::satb_pre_store(std::ptr::addr_of!((*meta).boxed_primitive));
    // GC_STORE_AUDIT(BARRIERED): private metadata child slot + exact barrier.
    (*meta).boxed_primitive = bits;
    crate::gc::runtime_write_barrier_slot(
        meta as usize,
        std::ptr::addr_of!((*meta).boxed_primitive) as usize,
        bits,
    );
}

/// A one-shot timer left the queue and its callback is about to run. Nothing
/// to keep without a handle: only a handle has a `refresh()`.
pub(super) fn begin_run(
    id: i64,
    handle: &crate::gc::RuntimeHandle<'_>,
    callback: &crate::gc::RuntimeHandle<'_>,
    args: &[crate::gc::RuntimeHandle<'_>],
    delay_ms: u64,
) {
    store::with_current(|timers| timers.begin_running(id));
    // The values and the record are raw below: no collection until published.
    let _no_move = crate::gc::GcSuppressScope::new();
    let Some(meta) = timeout_meta(handle.get_nanbox_f64()) else {
        return;
    };
    let head = [callback.get_nanbox_f64(), delay_ms as f64];
    let kept = if args.is_empty() {
        crate::array::js_array_from_f64(head.as_ptr(), 2)
    } else {
        let mut values = head.to_vec();
        values.extend(args.iter().map(|arg| arg.get_nanbox_f64()));
        crate::array::js_array_from_f64(values.as_ptr(), values.len() as u32)
    };
    unsafe {
        store_kept(meta, crate::value::js_nanbox_pointer(kept as i64).to_bits());
    }
}

/// The callback has returned or thrown, and its microtasks have not run yet:
/// the next refresh starts the timer as a new async resource. A timer that was
/// cleared by its number meanwhile keeps nothing.
pub(super) fn end_run(handle: &crate::gc::RuntimeHandle<'_>) {
    if store::with_current(|timers| timers.end_running()) {
        forget(handle.get_nanbox_f64());
    }
}

/// `clearTimeout` and its synonyms: a later `refresh()` finds nothing to start.
pub(super) fn forget(handle: f64) {
    if let Some(meta) = timeout_meta(handle) {
        unsafe {
            if (*meta).boxed_primitive != 0 {
                store_kept(meta, 0);
            }
        }
    }
}

/// `handle.refresh()`: move a queued timer's deadline, or start a fired one
/// again. Returns the handle, which a start can move.
pub(super) fn refresh_handle(handle: f64, id: i64) -> f64 {
    if refresh_queued(id) {
        return handle;
    }
    let Some(meta) = timeout_meta(handle) else {
        return handle;
    };
    let running = store::with_current(|timers| timers.running(id));
    if running == Some(true) {
        return handle;
    }
    let running = running.is_some();
    let kept = crate::value::JSValue::from_bits(unsafe { (*meta).boxed_primitive });
    if !kept.is_pointer() {
        // Never fired and not queued, or cleared.
        return handle;
    }
    let scope = crate::gc::RuntimeHandleScope::new();
    let handle = scope.root_nanbox_f64(handle);
    let kept = kept.as_pointer::<crate::array::ArrayHeader>();
    let callback = scope.root_nanbox_f64(crate::array::js_array_get_f64(kept, 0));
    let delay_ms = crate::array::js_array_get_f64(kept, 1) as u64;
    let args: Vec<f64> = (2..crate::array::js_array_length(kept))
        .map(|i| crate::array::js_array_get_f64(kept, i))
        .collect();
    let args = scope.root_nanbox_f64_slice(&args);
    unsafe { store_kept(meta, 0) };

    // Inside its own callback the timer is still the same async resource with
    // the same id, and `run_callback_entry` gives the entry its context and ids
    // back (`continue_run`). Later it is a new resource, as in node: its old
    // number names nothing any more. Either way the ref state stays.
    let has_ref = handle_has_ref(handle.get_nanbox_f64(), id);
    let id = if running { id } else { next_timer_id() };
    if !running {
        unsafe { set_timeout_id(meta, id) };
    }
    let deadline = loop_now(ensure_initialized()) + Duration::from_millis(delay_ms);
    let scheduled = register_scheduled_timer(id);
    record_timer_ref_state(id, has_ref);

    let mut context = crate::async_context::capture_context();
    let mut ids = AsyncResourceIds {
        async_id: 0,
        trigger_async_id: 0,
    };
    if !running {
        let context_roots = crate::async_context::root_snapshot(&scope, &context);
        ids = crate::async_hook_slots::init_scheduled_resource(
            "Timeout",
            handle.get_nanbox_f64(),
            None,
        );
        if let Some(state) = crate::async_hook_slots::resource_state::get(ids.async_id) {
            scope.root_raw_mut_ptr(state);
        }
        crate::async_context::refresh_snapshot_from_roots(&mut context, &context_roots);
    }
    let mut entry = Entry::callback(
        Due {
            id,
            class: Class::Timeout,
            deadline,
            delay_ms,
        },
        crate::value::js_nanbox_get_pointer(callback.get_nanbox_f64()),
        handle.get_nanbox_f64(),
        crate::gc::RuntimeHandleScope::refreshed_nanbox_f64_slice(&args),
        context,
        ids,
        Some(scheduled),
    );
    // An `init` hook may have called `unref()`.
    entry.refed = ref_states::timer_has_ref_state(id);
    store::with_current(|timers| timers.insert_timer(entry));
    sync_loop_timer();
    handle.get_nanbox_f64()
}

#[cfg(test)]
#[path = "rearm_tests.rs"]
mod tests;
