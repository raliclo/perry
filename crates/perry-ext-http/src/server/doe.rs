//! EXPERIMENT BRANCH ONLY: the switches of `perry_runtime::doe` this crate uses.
use std::cell::RefCell;
use std::time::{SystemTime, UNIX_EPOCH};

pub(crate) const COARSE_TIME: u32 = 1 << 18;
pub(crate) const TAIL_JOIN: u32 = 1 << 19;

unsafe extern "C" {
    safe fn js_doe_on(factor: u32) -> bool;
}

pub(crate) fn on(factor: u32) -> bool {
    js_doe_on(factor)
}

/// The text of a `Date` header for now. `coarsetime` keeps it for its second.
pub(crate) fn with_date<R>(f: impl FnOnce(&str) -> R) -> R {
    let now = SystemTime::now();
    if !on(COARSE_TIME) {
        return f(&httpdate::fmt_http_date(now));
    }
    thread_local!(static TEXT: RefCell<(u64, String)> = const { RefCell::new((u64::MAX, String::new())) });
    let second = now.duration_since(UNIX_EPOCH).map_or(0, |t| t.as_secs());
    TEXT.with_borrow_mut(|(at, text)| {
        if *at != second {
            *text = httpdate::fmt_http_date(now);
            *at = second;
        }
        f(text)
    })
}
