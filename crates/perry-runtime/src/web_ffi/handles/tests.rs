use super::*;
use crate::{gc, value};
use std::cell::{Cell, RefCell};

/// What the fake host was asked, newest last.
#[derive(Default)]
struct Asked {
    traces: Vec<(i32, Vec<u32>)>,
    calls: Vec<(u64, u64, u64, Vec<u64>, i32)>,
}

thread_local! {
    static ASKED: RefCell<Asked> = RefCell::default();
    static KIND: Cell<i32> = const { Cell::new(0) };
}

/// The page side of the imports, recording what the runtime asks.
pub(super) mod host {
    use super::*;

    pub(in super::super) unsafe fn perry_web_handle_get(_: u64, _: u64) -> u64 {
        value::TAG_UNDEFINED
    }
    pub(in super::super) unsafe fn perry_web_handle_set(_: u64, _: u64, _: u64) {}
    pub(in super::super) unsafe fn perry_web_handle_has(_: u64, _: u64) -> i32 {
        0
    }
    pub(in super::super) unsafe fn perry_web_handle_delete(_: u64, _: u64) -> i32 {
        0
    }
    pub(in super::super) unsafe fn perry_web_handle_call(
        target: u64,
        this: u64,
        key: u64,
        args: *const f64,
        count: usize,
        construct: i32,
    ) -> u64 {
        let words = std::slice::from_raw_parts(args, count)
            .iter()
            .map(|w| w.to_bits())
            .collect();
        ASKED.with(|asked| {
            asked
                .borrow_mut()
                .calls
                .push((target, this, key, words, construct))
        });
        7f64.to_bits()
    }
    pub(in super::super) unsafe fn perry_web_handle_kind(_: u64) -> i32 {
        KIND.with(Cell::get)
    }
    pub(in super::super) unsafe fn perry_web_handle_iterator(_: u64) -> u64 {
        value::TAG_UNDEFINED
    }
    pub(in super::super) unsafe fn perry_web_handle_global(_: u64) -> u64 {
        value::TAG_HOLE
    }
    pub(in super::super) unsafe fn perry_web_handle_trace(
        phase: i32,
        reached: *const u32,
        count: usize,
    ) {
        let ids = if count == 0 {
            Vec::new()
        } else {
            std::slice::from_raw_parts(reached, count).to_vec()
        };
        ASKED.with(|asked| asked.borrow_mut().traces.push((phase, ids)));
    }
}

fn page(id: u32) -> f64 {
    f64::from_bits(JS_HANDLE_TAG | u64::from(id))
}

/// The install entry without the process-wide `value::handle` hooks.
fn install() {
    gc::register_runtime_handle_root_scanner_for_tests();
    crate::value::page_handle::install(&OPS);
}

fn last_trace() -> (Vec<i32>, Vec<u32>) {
    ASKED.with(|asked| {
        let asked = asked.borrow();
        let phases = asked.traces.iter().map(|(phase, _)| *phase).collect();
        let mut reached = asked
            .traces
            .last()
            .map(|(_, ids)| ids.clone())
            .unwrap_or_default();
        reached.sort();
        (phases, reached)
    })
}

#[test]
fn a_full_collection_reports_the_page_ids_live_words_name() {
    install();
    let scope = gc::RuntimeHandleScope::new();
    let _root = scope.root_nanbox_f64(page(5));
    let array = crate::array::js_array_alloc(2);
    let array = crate::array::js_array_push_f64(array, page(9));
    let _array = scope.root_nanbox_f64(value::js_nanbox_pointer(array as i64));
    // Named by nothing live: released by the host.
    let _dropped = page(6);
    gc::js_gc_collect();
    let (phases, reached) = last_trace();
    assert_eq!(phases.last(), Some(&1), "the trace ends with a sweep");
    assert!(phases.contains(&0), "the host learns when the trace began");
    assert!(reached.contains(&5) && reached.contains(&9), "{reached:?}");
    assert!(!reached.contains(&6), "{reached:?}");
}

#[test]
fn an_uninstalled_runtime_reports_nothing() {
    gc::register_runtime_handle_root_scanner_for_tests();
    let scope = gc::RuntimeHandleScope::new();
    let _root = scope.root_nanbox_f64(page(5));
    gc::js_gc_collect();
    assert!(ASKED.with(|asked| asked.borrow().traces.is_empty()));
    assert!(
        crate::value::page_handle::ops(page(5)).is_none(),
        "an id word is no page value without the host"
    );
}

#[test]
fn a_page_function_unboxes_to_a_closure_that_passes_this_and_arguments() {
    install();
    let ptr = crate::value::page_handle::callee(page(4)).expect("a page value");
    let args = [1.0, 2.0];
    let result = unsafe {
        crate::closure::js_closure_call_array(ptr as i64, JsThis(value::TAG_TRUE), args.as_ptr(), 2)
    };
    assert_eq!(result, 7.0);
    let call = ASKED.with(|asked| asked.borrow().calls[0].clone());
    assert_eq!(
        call,
        (
            page(4).to_bits(),
            value::TAG_TRUE,
            value::TAG_UNDEFINED,
            vec![1f64.to_bits(), 2f64.to_bits()],
            0
        )
    );
    assert!(crate::value::page_handle::callee(1.5).is_none());
}
