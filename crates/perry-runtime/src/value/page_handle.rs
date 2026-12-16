//! The dispatch points' way to page values (`JS_HANDLE_TAG` words) on
//! `--target web-runtime`. `web_ffi::handles` installs [`PageOps`] when the host
//! asks it to; until then every lookup here answers `None`, so other targets
//! never reach a host.

use super::{JS_HANDLE_TAG, TAG_MASK};
use crate::closure::ClosureHeader;
use std::sync::atomic::{AtomicPtr, Ordering};

/// Each operation takes and returns value words.
pub(crate) struct PageOps {
    pub(crate) get: fn(f64, f64) -> f64,
    pub(crate) set: fn(f64, f64, f64),
    pub(crate) has: fn(f64, f64) -> bool,
    pub(crate) delete: fn(f64, f64) -> bool,
    /// `target`, `this`, a method key or `undefined`, the arguments, construct.
    pub(crate) call: unsafe fn(f64, f64, f64, *const f64, usize, bool) -> f64,
    pub(crate) iterator: fn(f64) -> f64,
    /// `None` when the page has no global of that name.
    pub(crate) global: fn(f64) -> Option<f64>,
    /// A closure that calls the page function.
    pub(crate) callee: fn(f64) -> *const ClosureHeader,
    /// A full trace begins, reaches a page id, finishes or is abandoned.
    pub(crate) trace_begin: fn(),
    pub(crate) observe: fn(u64),
    pub(crate) trace_finish: fn(),
    pub(crate) trace_abort: fn(),
}

static PAGE_OPS: AtomicPtr<PageOps> = AtomicPtr::new(std::ptr::null_mut());

pub(crate) fn install(ops: &'static PageOps) {
    PAGE_OPS.store(ops as *const PageOps as *mut PageOps, Ordering::Release);
}

/// The installed operations, for a global the program does not have.
#[inline]
pub(crate) fn page_ops() -> Option<&'static PageOps> {
    unsafe { PAGE_OPS.load(Ordering::Acquire).as_ref() }
}

/// The installed operations when `value` is a page value.
#[inline]
pub(crate) fn ops(value: f64) -> Option<&'static PageOps> {
    if value.to_bits() & TAG_MASK != JS_HANDLE_TAG {
        return None;
    }
    page_ops()
}

pub(crate) fn callee(value: f64) -> Option<*const ClosureHeader> {
    Some((ops(value)?.callee)(value))
}
