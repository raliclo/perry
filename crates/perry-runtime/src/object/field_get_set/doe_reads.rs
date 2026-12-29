//! Experiment only (doe/reads-1230, not for merge): the receivers of the
//! reads that leave the fast path, and the switches of the factors.
//! 僅供實驗，不合併：列出離開快速路徑的屬性讀取，以及各因子的開關。
use crate::object::ObjectHeader;
use std::cell::Cell;
use std::sync::atomic::{AtomicU8, Ordering::Relaxed};

const TRACE: u8 = 1;
const ABSENT: u8 = 2;
const GETTERS: u8 = 4;
const PROXY: u8 = 8;
const READY: u8 = 128;
static ON: AtomicU8 = AtomicU8::new(0);

#[cold]
#[inline(never)]
fn fill() -> u8 {
    let mut on = READY;
    for name in std::env::var("PERRY_DOE_READS").unwrap_or_default().split(',') {
        on |= match name {
            "trace" => TRACE,
            "absent" => ABSENT,
            "getters" => GETTERS,
            "proxy" => PROXY,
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

/// Factor `absent`: a name that a Map, Set, Promise or Date, or a class and
/// its parents, does not have is answered from the layouts.
#[inline(always)]
pub(crate) fn absent_on() -> bool {
    on(ABSENT)
}

/// Factor `proxy`: a trap is looked up, and a read without a trap forwarded,
/// by the layouts of the handler and the target.
#[inline(always)]
pub(crate) fn proxy_on() -> bool {
    on(PROXY)
}

/// The data value, or the proven absence (`undefined`), of `key` on `value`
/// by its layouts; `None` when they do not say (an accessor, an exotic
/// object, a key without an atom).
pub(crate) unsafe fn by_layout(value: f64, key: *const crate::StringHeader) -> Option<f64> {
    if key.is_null() {
        return None;
    }
    let atom = if crate::string::is_property_atom(key) {
        key
    } else {
        crate::string::existing_property_atom(key)?
    };
    let v = crate::object::layout_probe::native_row::member_value(
        value,
        crate::value::STRING_TAG | atom as u64,
    );
    (v.to_bits() != crate::value::TAG_HOLE).then_some(v)
}

/// The trap `name` of `handler` by its layouts, as [`by_layout`].
pub(crate) unsafe fn trap_by_layout(handler: f64, name: &str) -> Option<f64> {
    let hash = crate::object::key_bytes_hash(name.as_ptr(), name.len());
    by_layout(handler, crate::string::atom_lookup(name.as_bytes(), hash)?)
}

/// A Proxy without a `get` trap, whose target is an ordinary object.
pub(crate) unsafe fn target_by_layout(target: f64, key: f64) -> Option<f64> {
    let header = crate::value::addr_class::pointer_value_header(target.to_bits())?;
    if header.obj_type != crate::gc::GC_TYPE_OBJECT
        || !crate::value::is_heap_string_bits(key.to_bits())
    {
        return None;
    }
    let key = (key.to_bits() & crate::value::POINTER_MASK) as *const crate::StringHeader;
    let text =
        std::slice::from_raw_parts(crate::string::string_data(key), (*key).byte_len as usize);
    if matches!(text, b"apply" | b"call" | b"bind") {
        return None;
    }
    by_layout(target, key)
}

/// Factor `getters`: the last walk that ended at a getter, by the receiver's
/// layout and the key. The entry holds layouts and a slot, no heap address
/// but the key's (an atom lives as long as its agent); every use proves the
/// live chain again and reads the holder's current pair.
struct Entry {
    key: Cell<u64>,
    memo: crate::object::layout_probe::site_memo::ReadSiteMemo,
}
const ENTRIES: usize = 256;
#[thread_local]
static GETTER_MEMOS: [Entry; ENTRIES] = [const {
    Entry {
        key: Cell::new(0),
        memo: crate::object::layout_probe::site_memo::ReadSiteMemo::EMPTY,
    }
}; ENTRIES];

#[inline(always)]
unsafe fn entry_of(obj: *const ObjectHeader, hash: u64) -> &'static Entry {
    let mix = hash as u32 ^ (*obj).parent_class_id.wrapping_mul(0x9E37_79B1);
    &*std::ptr::addr_of!(GETTER_MEMOS[(mix ^ (mix >> 16)) as usize % ENTRIES])
}

/// The getter's answer for a read of `key` on `obj`, when a walk from this
/// layout has ended at a getter before.
#[inline(always)]
pub(crate) unsafe fn remembered_getter(
    obj: *const ObjectHeader,
    key: *const crate::StringHeader,
) -> Option<f64> {
    use crate::object::layout_probe::site_memo::{self, Answer};
    if !on(GETTERS)
        || key.is_null()
        || !crate::value::addr_class::is_above_handle_band(obj as usize)
        || !crate::string::is_property_atom(key)
    {
        return None;
    }
    let entry = entry_of(obj, crate::string::property_atom_hash(key));
    if entry.key.get() != crate::value::STRING_TAG | key as u64 {
        return None;
    }
    let dir = crate::object::shapes::ordinary_dir_addr();
    let Some(Answer::Getter(pair)) = site_memo::lookup(dir, obj, &entry.memo) else {
        return None;
    };
    let acc = crate::object::accessor_pair::getter_half_of_value(pair);
    super::get_slow::call_getter(obj, acc)
}

/// The walk for `key` on `obj` has just ended at a getter: remember it.
#[inline(always)]
pub(crate) unsafe fn remember_getter(obj: *const ObjectHeader, key: *const crate::StringHeader) {
    if !on(GETTERS) {
        return;
    }
    let hash = crate::string::property_atom_hash(key);
    let key_bits = crate::value::STRING_TAG | key as u64;
    let entry = entry_of(obj, hash);
    if entry.key.get() != key_bits {
        entry.memo.clear();
        entry.key.set(key_bits);
    }
    let dir = crate::object::shapes::ordinary_dir_addr();
    let _ = crate::object::layout_probe::site_memo::collect(dir, obj, key_bits, hash, &entry.memo);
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
