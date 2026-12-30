use super::*;
use std::cell::{Cell, RefCell};

thread_local! {
    static RUNS: RefCell<Vec<(bool, f64)>> = const { RefCell::new(Vec::new()) };
    /// How often the callback itself still refreshes its timer.
    static AGAIN: Cell<u32> = const { Cell::new(0) };
    static CLEARS: Cell<bool> = const { Cell::new(false) };
}

extern "C" fn timer_that_refreshes(
    _closure: *const crate::closure::ClosureHeader,
    this: crate::closure::JsThis,
    arg: f64,
) -> f64 {
    let this = this.as_f64();
    RUNS.with_borrow_mut(|runs| runs.push((timer_handle_id(this).is_some(), arg)));
    if AGAIN.get() > 0 {
        AGAIN.set(AGAIN.get() - 1);
        refresh_handle(this, timer_handle_id(this).unwrap());
    }
    if CLEARS.get() {
        js_clear_timeout_value(this);
    }
    f64::from_bits(crate::value::TAG_UNDEFINED)
}

/// Run timers phases, with a collection between them, until none is queued.
fn run_until_idle() -> usize {
    for _ in 0..200 {
        if !store::with_current(|timers| timers.has_timers()) {
            break;
        }
        std::thread::sleep(Duration::from_millis(2));
        phases::run_timers_phase();
        crate::gc::gc_collect_minor();
    }
    RUNS.with_borrow_mut(|runs| {
        let count = runs.len();
        assert!(
            runs.drain(..).all(|run| run == (true, 7.0)),
            "a run lost its `this` or its argument"
        );
        count
    })
}

#[test]
fn refresh_starts_a_fired_timer_again() {
    let _serial = crate::gc::global_side_table_test_lock();
    std::thread::spawn(|| {
        crate::gc::ensure_gc_initialized();
        let scope = crate::gc::RuntimeHandleScope::new();
        let closure = crate::closure::js_closure_alloc(crate::fn_info!(timer_that_refreshes, 1), 0);
        let args = [7.0];
        let object = unsafe { js_set_timeout_callback_args(closure as i64, 1.0, args.as_ptr(), 1) };
        let handle = scope.root_nanbox_f64(crate::value::js_nanbox_pointer(object));
        let id = || timer_handle_id(handle.get_nanbox_f64()).unwrap();
        let refresh = || refresh_handle(handle.get_nanbox_f64(), id());

        // Inside its own callback: the same timer goes on.
        let first = id();
        AGAIN.set(2);
        assert_eq!(run_until_idle(), 3);
        assert_eq!(id(), first);

        // After it fired: a new timer id, one run for two calls.
        js_timer_unref(first);
        refresh();
        refresh();
        assert_ne!(id(), first);
        assert_eq!(js_timer_has_ref(id()), 0, "refresh() kept unref()");
        assert_eq!(
            store::with_current(|timers| timers.refed_timers()),
            0,
            "an unref'd timer must not hold the loop"
        );
        js_clear_timeout_value(first as f64);
        assert_eq!(run_until_idle(), 1, "the old id names nothing");

        // Cleared after a refresh in the callback, then after firing.
        AGAIN.set(1);
        CLEARS.set(true);
        refresh();
        assert_eq!(run_until_idle(), 1);
        refresh();
        assert_eq!(run_until_idle(), 0, "a cleared timer started again");
    })
    .join()
    .expect("the probe thread must not panic");
}
