//! EXPERIMENT (#10495, `perry_abi::READ_CACHE`): a named read site keeps
//! where its last answer was found, for a key the receiver inherits or the
//! whole chain lacks.
//!
//! # What is kept, and why it stays true
//!
//! A [`ReadSite`] says: "a receiver on layout word `word`, while this agent's
//! read epoch is `epoch`, finds this site's key in the 8 bytes at `at`". An
//! absent key names [`PERRY_ABSENT_VALUE`], so both kinds are one path: two
//! compares, the load of `at`, the load of the value, and the hole test the
//! site has anyway. The value itself is never kept.
//!
//! 1. The word fixes the receiver's own keys, its kind and its [[Prototype]]
//!    (`shapes_prototype`: two objects share a word only if they share a
//!    prototype). A key added to the receiver, a delete, a relink, an overflow
//!    or a dictionary gives it another word. On 64-bit targets a word is not
//!    given to a second layout; a static word can come back with another
//!    prototype, which rule 3 covers.
//! 2. Only what the chain's desc proves is kept: a data key of the nearest
//!    holder, or a miss with no boundary. An accessor, a private or TEXT key,
//!    a Proxy, an exotic, native-alias or per-object receiver, a hole and an
//!    unbuilt desc are not kept.
//! 3. `crate::agent_ptrs::void_kept_reads` ends the epoch when a desc is
//!    rebuilt (every structural change of a marked prototype), when a
//!    prototype identity names another object, when a prototype's spill buffer
//!    is replaced, and when heap memory is freed or moved
//!    (`gc::heap_generation`, the maintainers' own funnel). So `at` is no
//!    root: no address outlives a collection.
//! 4. An epoch value is given out once in the process, so another agent's
//!    entry never matches. The words of an entry are not written together, so
//!    only one thread, the first that keeps an answer, writes and matches
//!    sites. Every other agent has [`READ_EPOCH_NONE`] in its slot, or with the
//!    table arm an epoch that no site holds.
//! 5. A plain store to the holder's slot needs nothing: the slot is read each
//!    time. A delete leaves a hole or a new layout, and a hole asks the probe.
use super::*;
use crate::codegen_abi::{
    AGENT_PTR_READ_EPOCH, READ_CACHE, READ_CACHE_ABSENT, READ_CACHE_INHERITED, READ_CACHE_OWN,
    READ_EPOCH_NONE, READ_SITE_MISSES,
};
use crate::object::chain_desc::{ChainDesc, Found, act};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

/// One compiled site's words, zero at start (`generic_dispatch.rs` reads them).
#[repr(C)]
pub struct ReadSite {
    /// Reads that found another layout or an answer that cannot be kept.
    misses: u32,
    word: u32,
    epoch: usize,
    at: usize,
    /// All ones when `at` is an offset in the receiver (the `own` arm).
    receiver: usize,
}
const _: () = assert!(std::mem::size_of::<ReadSite>() == 32);

/// Where an absent key's value is read.
#[unsafe(no_mangle)]
pub static PERRY_ABSENT_VALUE: u64 = crate::value::TAG_UNDEFINED;

/// The one thread whose agent uses sites, as `thread_native_id + 1`.
static SITE_THREAD: AtomicU64 = AtomicU64::new(0);
#[thread_local]
static OWNS_SITES: std::cell::Cell<u8> = std::cell::Cell::new(0);

#[inline]
fn owns_sites() -> bool {
    // A unit test owns the sites it made on its own stack.
    if cfg!(test) {
        return true;
    }
    match OWNS_SITES.get() {
        0 => {
            let won = crate::agent::current_agent() == crate::agent::PRIMARY_AGENT
                && SITE_THREAD.compare_exchange(0, 1, Relaxed, Relaxed).is_ok();
            OWNS_SITES.set(1 + won as u8);
            won
        }
        n => n == 2,
    }
}

/// A place a kept answer is read from.
enum Place {
    Fixed(usize),
    Receiver(usize),
}

const INLINE: usize = std::mem::size_of::<ObjectHeader>();

/// Where [`perry_probe_get`] finds `key_bits` on `obj`, when rules 1 and 2
/// let it be kept.
unsafe fn place(
    dir: *const u8,
    obj: *const ObjectHeader,
    key_bits: u64,
    hash: u64,
) -> Option<Place> {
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
    match own_entry_load(r, key_bits, hash) {
        Ok((_, _, load)) => {
            return (READ_CACHE & READ_CACHE_OWN != 0 && load & SPILL_LOAD == 0)
                .then_some(Place::Receiver(INLINE + load as usize * 8));
        }
        Err(false) => return None,
        Err(true) => {}
    }
    let absent = (READ_CACHE & READ_CACHE_ABSENT != 0)
        .then_some(Place::Fixed(std::ptr::addr_of!(PERRY_ABSENT_VALUE) as usize));
    let next = match inherited::link_of(dir, obj, r) {
        inherited::Next::End => return absent,
        inherited::Next::Object(next) => next,
        inherited::Next::Unknown => return None,
    };
    let d = chain_glue::desc_of(next);
    if d.is_null() {
        return None;
    }
    let e = match ChainDesc::lookup(d, key_bits, hash) {
        Found::Miss(boundary) if boundary.is_null() => return absent,
        Found::Hit(e) if (*e).act == act::DATA_INLINE => e,
        _ => return None,
    };
    if READ_CACHE & READ_CACHE_INHERITED == 0 {
        return None;
    }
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
    (*at != TAG_HOLE).then_some(Place::Fixed(at as usize))
}

/// [`perry_probe_get`] for a site whose kept answer did not match: the probe's
/// answer, and the site keeps where it was found. A GC leaf.
///
/// # Safety
/// As [`perry_probe_get`]; `site` is the site's own storage, used with one key.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn perry_probe_get_keep(
    dir: *const u8,
    obj_biased: i64,
    key_bits: u64,
    hash: u64,
    site: *mut ReadSite,
) -> f64 {
    let value = perry_probe_get(dir, obj_biased, key_bits, hash);
    if owns_sites() {
        let obj = (obj_biased as usize).wrapping_add(perry_abi::RECEIVER_HANDLE_FLOOR)
            as *const ObjectHeader;
        let found = place(dir, obj, key_bits, hash);
        let word = (*obj).parent_class_id;
        // The same layout under a new epoch is no sign of a mixed site.
        if found.is_none() || (*site).word != word {
            (*site).misses = (*site).misses.saturating_add(1).min(READ_SITE_MISSES);
        }
        if let Some(found) = found {
            (*site).epoch = crate::agent_ptrs::read_epoch_for_keeping();
            (*site).word = word;
            ((*site).at, (*site).receiver) = match found {
                Place::Fixed(at) => (at, 0),
                Place::Receiver(at) => (at, usize::MAX),
            };
        }
    }
    value
}

/// The table arm: kept answers of one agent by (layout word, key), for a key
/// the receiver does not own. It lies behind the probe's own-key lookup, so a
/// site holds nothing and an own read never comes here.
#[derive(Clone, Copy)]
struct Row {
    key_bits: u64,
    epoch: usize,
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

/// The chain's answer for a key that `obj`'s own list (record `r`) lacks.
#[inline(always)]
pub(super) unsafe fn table_get(
    dir: *const u8,
    obj: *const ObjectHeader,
    r: *mut ShapeRecord,
    key_bits: u64,
    hash: u64,
) -> f64 {
    let row = row_of((*obj).parent_class_id, hash).as_ptr();
    if (*row).word == (*obj).parent_class_id
        && (*row).key_bits == key_bits
        && (*row).epoch == crate::agent_ptrs::read(AGENT_PTR_READ_EPOCH).addr()
    {
        let value = *((*row).at as *const f64);
        if value.to_bits() != TAG_HOLE {
            return value;
        }
    }
    table_miss(dir, obj, r, key_bits, hash)
}

#[inline(never)]
unsafe fn table_miss(
    dir: *const u8,
    obj: *const ObjectHeader,
    r: *mut ShapeRecord,
    key_bits: u64,
    hash: u64,
) -> f64 {
    let value = inherited::inherited_get(dir, obj, r, key_bits, hash);
    if let Some(Place::Fixed(at)) = place(dir, obj, key_bits, hash) {
        let word = (*obj).parent_class_id;
        row_of(word, hash).set(Row {
            key_bits,
            epoch: crate::agent_ptrs::read_epoch_for_keeping(),
            at,
            word,
        });
    }
    value
}
const _: () = assert!(READ_EPOCH_NONE != 0);

#[cfg(test)]
#[path = "read_site_tests.rs"]
mod tests;
