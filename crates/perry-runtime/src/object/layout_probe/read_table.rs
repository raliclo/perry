//! EXPERIMENT (#10495, `perry_abi::READ_TABLE`): each agent keeps where its
//! last inherited and absent reads were answered, by (layout word, key).
//!
//! # What is kept, and why it stays true
//!
//! A [`Row`] says: "a receiver on layout word `word` whose own keys lack
//! `key_bits`, while this agent's read epoch is `epoch`, finds the key in the
//! 8 bytes at `at`". An absent key names [`ABSENT_VALUE`]. The value itself is
//! never kept. The table lies behind the probe's own-key lookup, so an own
//! read never comes here and a compiled site holds nothing.
//!
//! 1. The word fixes the receiver's own keys, its kind and its [[Prototype]]
//!    (`shapes_prototype`: two objects share a word only if they share a
//!    prototype). A key added to the receiver, a delete, a relink, an overflow
//!    or a dictionary gives it another word. A static word can come back with
//!    another prototype, which rule 3 covers.
//! 2. Only what the chain's desc proves is kept: a data key of the nearest
//!    holder, or a miss with no boundary. An accessor, a private or TEXT key,
//!    a Proxy, an exotic, native-alias or per-object receiver, a hole and an
//!    unbuilt desc are not kept: `at` is 0 and the walk answers.
//! 3. `crate::agent_ptrs::void_kept_reads` ends the epoch when a desc is
//!    rebuilt (every structural change of a marked prototype), when a
//!    prototype identity names another object, when a prototype's spill buffer
//!    is replaced, and when heap memory is freed or moved
//!    (`gc::heap_generation`). So `at` is no root: no address outlives a
//!    collection.
//! 4. The table is the thread's own, and an epoch value is given out once in
//!    the process.
//! 5. A plain store to the holder's slot needs nothing: the slot is read each
//!    time. A delete leaves a hole or a new layout, and a hole asks the walk.
//! 6. After [`CHANGES`] changes of one prototype nothing is kept through it,
//!    and its changes end no epoch any more (`chain_glue::rebuild`).
use super::*;
use crate::codegen_abi::{AGENT_PTR_READ_EPOCH, READ_TABLE};
use crate::object::chain_desc::{ChainDesc, Found, act};
use std::sync::atomic::{AtomicBool, AtomicPtr, AtomicU64, Ordering::Relaxed};

/// Changes of a prototype before its chain is kept no more.
pub(super) const CHANGES: u32 = 64;
const INLINE: usize = std::mem::size_of::<ObjectHeader>();
static ABSENT_VALUE: u64 = crate::value::TAG_UNDEFINED;

static ON: AtomicBool = AtomicBool::new(READ_TABLE == 1);
/// The counting build's counters, in the file the harness reads.
static COUNTERS: AtomicPtr<AtomicU64> = AtomicPtr::new(std::ptr::null_mut());
/// Every `perry_probe_get`.
pub(crate) const READS: usize = 0;
/// A receiver without a table of its own lacks the key.
pub(crate) const OWN_MISS: usize = 1;
/// ... and has the shadow bit.
pub(crate) const OVERFLOW: usize = 2;
/// ... and its key list proves nothing by a miss.
pub(crate) const NO_PROOF: usize = 3;
/// ... and its prototype is null.
pub(crate) const NULL: usize = 4;
/// A receiver with a table of its own lacks the key.
pub(crate) const OWNED_MISS: usize = 5;
/// The table is asked.
pub(crate) const ASKED: usize = 6;
/// ... and answers.
pub(crate) const HIT: usize = 7;
/// ... and says that the answer has no place.
pub(crate) const NO_PLACE: usize = 8;
/// ... and is filled with a place.
pub(crate) const FILLED: usize = 9;
/// ... and is filled without one.
pub(crate) const FILLED_NO_PLACE: usize = 10;
/// An epoch that had kept something ends.
pub(crate) const VOIDS: usize = 11;

#[inline(always)]
pub(crate) fn on() -> bool {
    READ_TABLE == 1 || (READ_TABLE == 2 && ON.load(Relaxed))
}
#[inline(always)]
pub(crate) fn count(what: usize) {
    if READ_TABLE == 2 {
        let counters = COUNTERS.load(Relaxed);
        if !counters.is_null() {
            // SAFETY: a mapped page of counters, never unmapped.
            unsafe { (*counters.add(what)).fetch_add(1, Relaxed) };
        }
    }
}
/// The counting build's switches, read when the program starts.
pub(crate) fn start() {
    #[cfg(unix)]
    if READ_TABLE == 2 {
        ON.store(
            std::env::var_os("PERRY_DOE_TABLE").is_some_and(|v| v == "1"),
            Relaxed,
        );
        let Some(path) = std::env::var_os("PERRY_DOE_COUNT") else {
            return;
        };
        if !COUNTERS.load(Relaxed).is_null() {
            return;
        }
        use std::os::fd::AsRawFd;
        let file = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(path)
            .expect("PERRY_DOE_COUNT");
        file.set_len(4096).expect("PERRY_DOE_COUNT");
        // SAFETY: a fresh shared mapping of the file's one page.
        let page = unsafe {
            libc::mmap(
                std::ptr::null_mut(),
                4096,
                libc::PROT_READ | libc::PROT_WRITE,
                libc::MAP_SHARED,
                file.as_raw_fd(),
                0,
            )
        };
        assert!(page != libc::MAP_FAILED, "PERRY_DOE_COUNT");
        COUNTERS.store(page.cast(), Relaxed);
    }
}

/// Where the chain of `obj` holds `key_bits`, when rules 1, 2 and 6 let it be
/// kept.
unsafe fn place(
    dir: *const u8,
    obj: *const ObjectHeader,
    key_bits: u64,
    hash: u64,
) -> Option<usize> {
    let word = (*obj).parent_class_id;
    if verify::on()
        || crate::gc::heap_generation::heap_change_open()
        || (*obj).class_id == crate::object::deferred_namespace::DEFERRED_NAMESPACE_CLASS_ID
        || !crate::object::shapes::is_site_matchable_layout_word(word)
    {
        return None;
    }
    let r = record_of(dir, LayoutWord(word));
    if r.is_null()
        || !(*r).present()
        || !(*r).kind_is(crate::object::shapes::ShapeObjectKind::Ordinary)
        || !positional_layout(&*r)
        || (*r).proto_id == crate::object::shapes::PROTO_ID_RECORD_HELD
        || (*r).proto_id == crate::object::shapes::PROTO_ID_PER_OBJECT
        || !inherited::walks_from(obj, r)
    {
        return None;
    }
    #[cfg(feature = "native-host-objects")]
    if !crate::object::global_this::host_core_intrinsics::default_link_is_the_cell() {
        return None;
    }
    if !matches!(own_entry_load(r, key_bits, hash), Err(true)) {
        return None;
    }
    let absent = Some(std::ptr::addr_of!(ABSENT_VALUE) as usize);
    let next = match inherited::link_of(dir, obj, r) {
        inherited::Next::End => return absent,
        inherited::Next::Object(next) => next,
        inherited::Next::Unknown => return None,
    };
    let d = chain_glue::desc_of(next);
    if d.is_null() || chain_glue::changes_often(next) {
        return None;
    }
    let e = match ChainDesc::lookup(d, key_bits, hash) {
        Found::Miss(boundary) if boundary.is_null() => return absent,
        Found::Hit(e) if (*e).act == act::DATA_INLINE => e,
        _ => return None,
    };
    let holder = chain_glue::obj_of((*e).holder);
    let load = (*e).load;
    let at = if load & SPILL_LOAD == 0 {
        (holder as usize + INLINE + load as usize * 8) as *const u64
    } else {
        let slot = if load == NO_LOAD {
            let rh = record_of(dir, LayoutWord((*holder).parent_class_id));
            if rh.is_null() || !positional_layout(&*rh) || (*rh).object_kind().is_function_layout()
            {
                return None;
            }
            spill_slot(&*rh, (*rh).keys as usize as *const _, (*e).loc)?
        } else {
            load & !SPILL_LOAD
        };
        // `Some` proves the meta record, the buffer and the index.
        crate::object::spill::spill_get_present(holder as usize, slot as usize)?;
        let meta = crate::meta_read!(crate::meta_obj_from_storage!(holder as *mut _, slot));
        let spill = (*meta).spill as *const crate::array::ArrayHeader;
        (crate::array::array_elements_ptr(spill) as *const u64).add(slot as usize)
    };
    (*at != TAG_HOLE).then_some(at as usize)
}

#[derive(Clone, Copy)]
struct Row {
    key_bits: u64,
    /// 0: an empty row.
    epoch: usize,
    /// 0: the answer has no place that can be kept.
    at: usize,
    word: u32,
}
const ROWS: usize = 256;
#[thread_local]
static TABLE: [std::cell::Cell<Row>; ROWS] = [const {
    std::cell::Cell::new(Row {
        key_bits: 0,
        epoch: 0,
        at: 0,
        word: 0,
    })
}; ROWS];

#[inline(always)]
fn row_of(word: u32, hash: u64) -> &'static std::cell::Cell<Row> {
    let mixed = (hash ^ u64::from(word)).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    // SAFETY: this thread's const-initialised table without drop glue; the
    // reference does not leave the thread.
    unsafe { &*std::ptr::addr_of!(TABLE[(mixed >> 56) as usize]) }
}

/// The chain's answer for a key that `obj`'s own list (record `r`) lacks. Out
/// of line, a tail of `own_miss`, so the walk's frameless leaf pays nothing.
#[inline(never)]
pub(super) unsafe fn get(
    dir: *const u8,
    obj: *const ObjectHeader,
    r: *mut ShapeRecord,
    key_bits: u64,
    hash: u64,
) -> f64 {
    count(ASKED);
    let row = row_of((*obj).parent_class_id, hash).as_ptr();
    if (*row).word == (*obj).parent_class_id
        && (*row).key_bits == key_bits
        && (*row).epoch == crate::agent_ptrs::read(AGENT_PTR_READ_EPOCH).addr()
    {
        if (*row).at == 0 {
            count(NO_PLACE);
            return inherited::inherited_get(dir, obj, r, key_bits, hash);
        }
        let value = *((*row).at as *const f64);
        if value.to_bits() != TAG_HOLE {
            count(HIT);
            return value;
        }
    }
    fill(dir, obj, r, key_bits, hash)
}

#[inline(never)]
unsafe fn fill(
    dir: *const u8,
    obj: *const ObjectHeader,
    r: *mut ShapeRecord,
    key_bits: u64,
    hash: u64,
) -> f64 {
    let word = (*obj).parent_class_id;
    // Until the epoch ends, no second search for a place.
    let at = place(dir, obj, key_bits, hash).unwrap_or(0);
    if !crate::gc::heap_generation::heap_change_open() {
        row_of(word, hash).set(Row {
            key_bits,
            epoch: crate::agent_ptrs::read_epoch_for_keeping(),
            at,
            word,
        });
    }
    if at != 0 {
        count(FILLED);
        // `place` has found a value there.
        return *(at as *const f64);
    }
    count(FILLED_NO_PLACE);
    inherited::inherited_get(dir, obj, r, key_bits, hash)
}

#[cfg(test)]
#[path = "read_table_tests.rs"]
mod tests;
