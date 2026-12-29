//! `thenlatch`: the receiver half of [`super::definitely_no_then`], proved
//! once per layout instead of once per value.
//!
//! A layout word is process-unique and never reused, and names the key list
//! and the `[[Prototype]]` identity. What it does not name (descriptors, an
//! exotic read, a prototype in the meta record) is read from the value on
//! every call, and so is the shadow bit of the intrinsic prototypes.

use super::{OwnScan, own_then_scan};
use crate::object::ObjectHeader;
use crate::object::builtin_proto::{BuiltinProto, pristine, prototype_unwritten};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

const ENTRIES: usize = 64;
/// `layout word << 32 | class id` of a layout whose values have no own `then`
/// and inherit from nothing or from `%Object.prototype%`.
static PROVED: [AtomicU64; ENTRIES] = [const { AtomicU64::new(0) }; ENTRIES];

/// Is `Get(value, "then")` undefined, with nothing to observe? `false` says
/// only that this module does not know.
#[inline]
pub(crate) fn no_then(value: f64) -> bool {
    #[cfg(feature = "native-host-objects")]
    if crate::gc::host_active() {
        return false;
    }
    let bits = value.to_bits();
    let Some(header) = crate::value::addr_class::pointer_value_header(bits) else {
        return false;
    };
    if header.gc_flags & crate::gc::GC_FLAG_FORWARDED != 0
        || super::super::subclass::PROMISE_SUBCLASS_EVER.load(Relaxed)
    {
        return false;
    }
    let addr = (bits & crate::value::POINTER_MASK) as usize;
    // SAFETY: a live, unforwarded cell of the type its header names.
    unsafe {
        if crate::gc_type_is_object!(header.obj_type) {
            plain_object(addr as *const ObjectHeader, header._reserved)
        } else if crate::gc_type_is_array!(header.obj_type) {
            crate::array::array_has_plain_shape_resolved(addr as *const crate::array::ArrayHeader)
                && pristine(BuiltinProto::Array)
        } else if header.obj_type == crate::gc::GC_TYPE_CLOSURE {
            let closure = addr as *const crate::closure::ClosureHeader;
            (*closure).props.is_null()
                && crate::closure::shape::closure_on_plain_function_shape(closure)
                && crate::closure::shape::closure_on_base_identity(closure)
                && pristine(BuiltinProto::Function)
        } else {
            false
        }
    }
}

#[inline]
unsafe fn plain_object(obj: *const ObjectHeader, flags: u16) -> bool {
    const BLOCKING: u16 = crate::gc::OBJ_FLAG_HAS_DESCRIPTORS
        | crate::gc::OBJ_FLAG_STABLE_TOMBSTONES
        | crate::gc::OBJ_FLAG_TYPED_ARRAY_PROTO;
    if flags & BLOCKING != 0 || !prototype_unwritten(BuiltinProto::Object) {
        return false;
    }
    let Some(word) = crate::object::layout_probe::site_memo::ordinary_word(obj) else {
        return false;
    };
    let link = crate::object::shapes::object_prototype_word(obj);
    if link != 0 && link != crate::value::TAG_NULL {
        return false;
    }
    let memo = crate::object::class_image::process_shared_memo(&PROVED);
    if memo.is_null() {
        return false;
    }
    let key = u64::from(word) << 32 | u64::from((*obj).class_id);
    let entry = &(&*memo)[word as usize % ENTRIES];
    entry.load(Relaxed) == key || prove(obj, entry, key)
}

/// The full proof for a layout seen for the first time; the caller's checks
/// of this value hold.
#[cold]
#[inline(never)]
unsafe fn prove(obj: *const ObjectHeader, entry: &AtomicU64, key: u64) -> bool {
    let proved = crate::object::object_is_regular(obj)
        && crate::object::shapes::object_is_plain_record(obj)
        && crate::object::native_this_alias::object_alias(obj).is_none()
        && matches!(own_then_scan(obj), OwnScan::NoThen)
        && (crate::object::shapes::object_prototype_is_null(obj)
            || crate::object::prototype_chain::object_static_prototype(obj as usize).is_none());
    if proved {
        entry.store(key, Relaxed);
    }
    proved
}
