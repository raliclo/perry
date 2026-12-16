//! Page values behind `JS_HANDLE_TAG` words on `--target web-runtime`.
//!
//! `perry-host.js` keeps the page value of each id. [`install`], which
//! `perry_web_ffi_install` runs before `_start`, sets the JS-handle hooks of
//! `value::handle` and `value::page_handle`, through which the other dispatch
//! points reach the host imports. Converting to text, JSON and awaiting are
//! `web_ffi.rs`'s. Nothing outside this file names an import, so only a link
//! that exports the install entry imports `perry_web_handle`.
//!
//! An id lives while a word naming it is reachable: each full trace reports the
//! ids it reached ([`observe`]) and the host releases the others that existed
//! when the trace began (`docs/src/platforms/wasm.md`, "Page values").

use crate::closure::{ClosureHeader, JsThis};
use crate::value::page_handle::PageOps;
use crate::value::{JS_HANDLE_TAG, TAG_HOLE, TAG_MASK, TAG_UNDEFINED};
use std::cell::RefCell;
use std::collections::HashSet;

#[cfg(test)]
mod tests;

crate::perry_thread_local! {
    static REACHED: RefCell<HashSet<u32>> = RefCell::default();
}

fn word(bits: u64) -> f64 {
    f64::from_bits(bits)
}

fn name_key(name: *const i8, length: usize) -> f64 {
    let string = crate::string::js_string_from_bytes(name.cast(), length as u32);
    crate::value::js_nanbox_string(string as i64)
}

fn get(handle: f64, key: f64) -> f64 {
    word(unsafe { host::perry_web_handle_get(handle.to_bits(), key.to_bits()) })
}

fn set(handle: f64, key: f64, value: f64) {
    unsafe { host::perry_web_handle_set(handle.to_bits(), key.to_bits(), value.to_bits()) }
}

fn has(handle: f64, key: f64) -> bool {
    unsafe { host::perry_web_handle_has(handle.to_bits(), key.to_bits()) != 0 }
}

fn delete(handle: f64, key: f64) -> bool {
    unsafe { host::perry_web_handle_delete(handle.to_bits(), key.to_bits()) != 0 }
}

unsafe fn call(
    target: f64,
    this: f64,
    key: f64,
    args: *const f64,
    count: usize,
    construct: bool,
) -> f64 {
    // The host reads the words before it allocates anything.
    let args = if count == 0 {
        std::ptr::NonNull::dangling().as_ptr()
    } else {
        args
    };
    word(host::perry_web_handle_call(
        target.to_bits(),
        this.to_bits(),
        key.to_bits(),
        args,
        count,
        construct as i32,
    ))
}

fn iterator(handle: f64) -> f64 {
    word(unsafe { host::perry_web_handle_iterator(handle.to_bits()) })
}

fn global(name: f64) -> Option<f64> {
    let bits = unsafe { host::perry_web_handle_global(name.to_bits()) };
    (bits != TAG_HOLE).then(|| word(bits))
}

static OPS: PageOps = PageOps {
    get,
    set,
    has,
    delete,
    call,
    iterator,
    global,
    callee,
    trace_begin,
    observe,
    trace_finish,
    trace_abort,
};

extern "C" fn get_property(handle: f64, name: *const i8, length: usize) -> f64 {
    get(handle, name_key(name, length))
}

extern "C" fn array_get(handle: f64, index: i32) -> f64 {
    get(handle, f64::from(index))
}

extern "C" fn array_length(handle: f64) -> i32 {
    let length = get(handle, name_key(b"length".as_ptr().cast(), 6));
    if crate::value::JSValue::from_bits(length.to_bits()).is_number() {
        length as i32
    } else {
        0
    }
}

unsafe extern "C" fn call_method(
    handle: f64,
    name: *const i8,
    length: usize,
    args: *const f64,
    count: usize,
) -> f64 {
    // The key's allocation may move what `args` names: copy them first.
    let words = std::slice::from_raw_parts(args, count).to_vec();
    let scope = crate::gc::RuntimeHandleScope::new();
    let rooted: Vec<_> = words
        .iter()
        .map(|&word| scope.root_nanbox_f64(word))
        .collect();
    let key = name_key(name, length);
    let words: Vec<f64> = rooted.iter().map(|word| word.get_nanbox_f64()).collect();
    call(handle, handle, key, words.as_ptr(), words.len(), false)
}

unsafe extern "C" fn type_of(handle: f64) -> i32 {
    host::perry_web_handle_kind(handle.to_bits())
}

/// The body of the closure a page function unboxes to ([`callee`]).
unsafe extern "C" fn trampoline(
    closure: *const ClosureHeader,
    this: JsThis,
    args: *const f64,
    count: usize,
) -> f64 {
    let handle = crate::closure::js_closure_get_capture_f64(closure, 0);
    call(
        handle,
        this.as_f64(),
        word(TAG_UNDEFINED),
        args,
        count,
        false,
    )
}

/// The closure a call site that unboxes the page function `callee` calls: one
/// that passes its receiver and arguments to it.
fn callee(callee: f64) -> *const ClosureHeader {
    let closure = crate::closure::js_closure_alloc(crate::fn_info!(native_args trampoline, 0), 1);
    crate::closure::js_closure_set_capture_f64(closure, 0, callee);
    closure
}

/// The host holds enough ids to sweep: collect fully at the next safe poll.
#[unsafe(no_mangle)]
pub extern "C" fn perry_web_handle_pressure() {
    crate::gc::perry_ffi_gc_request_handle_collection();
}

/// Makes page handles readable and callable.
pub(super) fn install() {
    crate::value::js_set_handle_object_get_property(get_property);
    crate::value::js_set_handle_array_get(array_get);
    crate::value::js_set_handle_array_length(array_length);
    crate::value::js_set_handle_call_method(call_method);
    crate::value::js_set_handle_typeof(type_of);
    crate::value::page_handle::install(&OPS);
}

/// A full trace begins: it reports the page ids it reaches.
fn trace_begin() {
    REACHED.with(|reached| reached.borrow_mut().clear());
    unsafe { host::perry_web_handle_trace(0, std::ptr::null(), 0) };
}

/// A traced word: a page id it names stays.
fn observe(bits: u64) {
    if bits & TAG_MASK == JS_HANDLE_TAG {
        REACHED.with(|reached| reached.borrow_mut().insert(bits as u32));
    }
}

/// The trace finished: the host releases the ids it did not reach.
fn trace_finish() {
    let reached: Vec<u32> = REACHED.with(|reached| reached.borrow_mut().drain().collect());
    unsafe { host::perry_web_handle_trace(1, reached.as_ptr(), reached.len()) };
}

/// The trace was abandoned: it decides nothing.
fn trace_abort() {
    REACHED.with(|reached| reached.borrow_mut().clear());
}

#[cfg(all(target_arch = "wasm32", not(test)))]
mod host {
    #[link(wasm_import_module = "perry_web_handle")]
    unsafe extern "C-unwind" {
        pub(super) fn perry_web_handle_get(handle: u64, key: u64) -> u64;
        pub(super) fn perry_web_handle_set(handle: u64, key: u64, value: u64);
        pub(super) fn perry_web_handle_has(handle: u64, key: u64) -> i32;
        pub(super) fn perry_web_handle_delete(handle: u64, key: u64) -> i32;
        pub(super) fn perry_web_handle_call(
            target: u64,
            this: u64,
            key: u64,
            args: *const f64,
            count: usize,
            construct: i32,
        ) -> u64;
        /// 1 for a function, else 0.
        pub(super) fn perry_web_handle_kind(handle: u64) -> i32;
        pub(super) fn perry_web_handle_iterator(handle: u64) -> u64;
        pub(super) fn perry_web_handle_global(name: u64) -> u64;
        pub(super) fn perry_web_handle_trace(phase: i32, reached: *const u32, count: usize);
    }
}

#[cfg(test)]
use tests::host;

/// No host outside the browser: the install entry is never called there.
#[cfg(not(any(test, target_arch = "wasm32")))]
mod host {
    pub(super) unsafe fn perry_web_handle_get(_: u64, _: u64) -> u64 {
        crate::value::TAG_UNDEFINED
    }
    pub(super) unsafe fn perry_web_handle_set(_: u64, _: u64, _: u64) {}
    pub(super) unsafe fn perry_web_handle_has(_: u64, _: u64) -> i32 {
        0
    }
    pub(super) unsafe fn perry_web_handle_delete(_: u64, _: u64) -> i32 {
        0
    }
    pub(super) unsafe fn perry_web_handle_call(
        _: u64,
        _: u64,
        _: u64,
        _: *const f64,
        _: usize,
        _: i32,
    ) -> u64 {
        crate::value::TAG_UNDEFINED
    }
    pub(super) unsafe fn perry_web_handle_kind(_: u64) -> i32 {
        0
    }
    pub(super) unsafe fn perry_web_handle_iterator(_: u64) -> u64 {
        crate::value::TAG_UNDEFINED
    }
    pub(super) unsafe fn perry_web_handle_global(_: u64) -> u64 {
        crate::value::TAG_HOLE
    }
    pub(super) unsafe fn perry_web_handle_trace(_: i32, _: *const u32, _: usize) {}
}
