//! The strings `process.env.X` answered, until the environment changes.
//!
//! Every write through the runtime moves one process-wide generation, after it
//! landed. A read takes the generation before it asks the environment, so an
//! answer that a write overtook is stored under the old generation and never
//! served. Native code that calls `setenv` itself moves nothing: loading a
//! library at run time turns the table off for good. Such code linked into the
//! program is not seen.

use crate::string::StringHeader;
use crate::value::JSValue;
use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

const ENTRIES: usize = 64;
static ENV_GENERATION: AtomicU64 = AtomicU64::new(1);
static FOREIGN_CODE: AtomicBool = AtomicBool::new(false);

struct Entry {
    generation: u64,
    name: Box<[u8]>,
    value: f64,
}

crate::perry_thread_local! {
    static TABLE: RefCell<Vec<Option<Entry>>> = const { RefCell::new(Vec::new()) };
}

/// The environment of some thread changed; called after the change.
pub(crate) fn note_write() {
    ENV_GENERATION.fetch_add(1, Ordering::Release);
}

/// A library was loaded that can call `setenv` itself.
pub(crate) fn note_foreign_code() {
    FOREIGN_CODE.store(true, Ordering::Release);
}

unsafe fn name_bytes<'a>(name: *const StringHeader) -> &'a [u8] {
    std::slice::from_raw_parts(crate::string::string_data(name), (*name).byte_len as usize)
}

/// `read(name)`, or the answer it gave before.
///
/// # Safety
/// `name` is null or a live string.
pub(super) unsafe fn value(
    name: *const StringHeader,
    read: impl FnOnce(*const StringHeader) -> f64,
) -> f64 {
    if !crate::value::addr_class::is_above_handle_band(name as usize)
        || FOREIGN_CODE.load(Ordering::Acquire)
        || cfg!(perry_gc_instruments)
    {
        return read(name);
    }
    let generation = ENV_GENERATION.load(Ordering::Acquire);
    let bytes = name_bytes(name);
    let at = bytes
        .iter()
        .rev()
        .take(8)
        .fold(bytes.len(), |hash, &b| hash.wrapping_mul(31) ^ b as usize)
        % ENTRIES;
    let known = TABLE.try_with(|table| match table.borrow().get(at) {
        Some(Some(e)) if e.generation == generation && *e.name == *bytes => Some(e.value),
        _ => None,
    });
    if let Ok(Some(value)) = known {
        return value;
    }
    // `read` allocates and can collect; the name is copied before it.
    let owned: Box<[u8]> = bytes.into();
    let value = read(name);
    let _ = TABLE.try_with(|table| {
        let mut table = table.borrow_mut();
        if table.is_empty() {
            table.resize_with(ENTRIES, || None);
        }
        table[at] = Some(Entry {
            generation,
            name: owned,
            value,
        });
    });
    value
}

pub(super) fn scan_roots_mut(visitor: &mut crate::gc::RuntimeRootVisitor<'_>) {
    // A collection during thread exit finds no table, and nothing reads it then.
    let _ = TABLE.try_with(|table| {
        for entry in table.borrow_mut().iter_mut().flatten() {
            if !JSValue::from_bits(entry.value.to_bits()).is_undefined() {
                visitor.visit_nanbox_f64_slot(&mut entry.value);
            }
        }
    });
}
