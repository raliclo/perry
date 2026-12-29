//! Experiment only (doe/reads-1230, not for merge): the receivers of the
//! reads that leave the fast path, and the switches of the factors.
//! 僅供實驗，不合併：列出離開快速路徑的屬性讀取，以及各因子的開關。
use crate::object::ObjectHeader;
use std::cell::Cell;
use std::sync::atomic::{AtomicU8, Ordering::Relaxed};

const TRACE: u8 = 1;
const READY: u8 = 128;
static ON: AtomicU8 = AtomicU8::new(0);

#[cold]
#[inline(never)]
fn fill() -> u8 {
    let mut on = READY;
    for name in std::env::var("PERRY_DOE_READS").unwrap_or_default().split(',') {
        on |= match name {
            "trace" => TRACE,
            _ => 0,
        };
    }
    ON.store(on, Relaxed);
    on
}

#[inline(always)]
fn on(bit: u8) -> bool {
    let mut on = ON.load(Relaxed);
    if on == 0 {
        on = fill();
    }
    on & bit != 0
}

#[inline(always)]
pub(crate) fn trace_on() -> bool {
    on(TRACE)
}

thread_local! {
    static PATH: Cell<char> = const { Cell::new('?') };
}

/// The branch that answers the read being traced.
#[inline(always)]
pub(crate) fn path(c: char) {
    if trace_on() {
        PATH.with(|p| p.set(c));
    }
}

/// `DOE_READ kind class name path answer`, one line on stderr per read.
#[cold]
#[inline(never)]
pub(crate) fn traced(obj: i64, key: *const crate::StringHeader, read: impl FnOnce() -> f64) -> f64 {
    let (kind, class, name) = unsafe {
        let name = if key.is_null() {
            String::from("?")
        } else {
            let text = std::slice::from_raw_parts(
                crate::string::string_data(key),
                (*key).byte_len as usize,
            );
            String::from_utf8_lossy(text).replace(char::is_whitespace, "_")
        };
        if crate::value::addr_class::is_proxy_cell(obj as usize) {
            (String::from("proxy"), 0, name)
        } else if !crate::value::addr_class::is_above_handle_band(obj as usize) {
            (String::from("handle"), 0, name)
        } else {
            match crate::value::addr_class::try_read_gc_header(obj as usize) {
                Some(h) if h.obj_type == crate::gc::GC_TYPE_OBJECT => {
                    (String::from("object"), (*(obj as *const ObjectHeader)).class_id, name)
                }
                Some(h) => (format!("gc{}", h.obj_type), 0, name),
                None => (String::from("nogc"), 0, name),
            }
        }
    };
    let outer = PATH.with(|p| p.replace('?'));
    let value = read();
    let by = PATH.with(|p| p.replace(outer));
    let answer = if value.to_bits() == crate::value::TAG_UNDEFINED {
        "undefined"
    } else {
        "value"
    };
    eprintln!("DOE_READ {kind} {class} {name} {by} {answer}");
    value
}
