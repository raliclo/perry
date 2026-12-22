//! JavaScript values carried by wasm `externref`s.
//!
//! The host keeps an `externref`'s payload as an opaque `u64` for as long as
//! the store lives, out of the collector's sight, and a collection can move
//! the value. So the payload is an index into this table, which the
//! active-call root scanner visits, and never the value's own bits. A value
//! keeps its index, and stays alive, for the thread's lifetime: the host
//! never reports that wasm dropped a reference.

use std::cell::RefCell;
use std::collections::BTreeMap;

use crate::value::{TAG_NULL, TAG_UNDEFINED};

struct ExternRefTable {
    values: Vec<f64>,
    /// Value bits to index. Valid only while `moved` is false.
    index: BTreeMap<u64, u64>,
    /// A collection visited `values` and may have rewritten them.
    moved: bool,
}

crate::perry_thread_local! {
    static EXTERNREFS: RefCell<ExternRefTable> = const {
        RefCell::new(ExternRefTable { values: Vec::new(), index: BTreeMap::new(), moved: false })
    };
}

/// The payload wasm holds for `value`; `null` is the host's null payload.
pub(super) fn to_externref(value: f64) -> u64 {
    let bits = value.to_bits();
    if bits == TAG_NULL {
        return TAG_NULL;
    }
    // No allocation below can collect, so the borrow never meets the scanner.
    EXTERNREFS.with(|table| {
        let mut table = table.borrow_mut();
        let table = &mut *table;
        if table.moved {
            table.index = (0u64..)
                .zip(&table.values)
                .map(|(index, value)| (value.to_bits(), index))
                .collect();
            table.moved = false;
        }
        *table.index.entry(bits).or_insert_with(|| {
            table.values.push(value);
            table.values.len() as u64 - 1
        })
    })
}

/// The value of a payload made by [`to_externref`].
pub(super) fn from_externref(payload: u64) -> f64 {
    if payload == TAG_NULL {
        return f64::from_bits(TAG_NULL);
    }
    EXTERNREFS
        .with(|table| table.borrow().values.get(payload as usize).copied())
        .unwrap_or(f64::from_bits(TAG_UNDEFINED))
}

pub(super) fn scan_externref_roots(visitor: &mut crate::gc::RuntimeRootVisitor<'_>) {
    EXTERNREFS.with(|table| {
        let mut table = table.borrow_mut();
        if table.values.is_empty() {
            return;
        }
        table.moved = true;
        for value in table.values.iter_mut() {
            visitor.visit_nanbox_f64_slot(value);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_value_keeps_one_payload_and_null_stays_null() {
        let object = crate::value::js_nanbox_pointer(crate::object::js_object_alloc(0, 0) as i64);
        let scope = crate::gc::RuntimeHandleScope::new();
        let object = scope.root_nanbox_f64(object);
        let payload = to_externref(object.get_nanbox_f64());
        assert_eq!(to_externref(object.get_nanbox_f64()), payload);
        assert_eq!(
            from_externref(payload).to_bits(),
            object.get_nanbox_f64().to_bits()
        );
        let undefined = to_externref(f64::from_bits(TAG_UNDEFINED));
        assert_ne!(undefined, TAG_NULL);
        assert_eq!(from_externref(undefined).to_bits(), TAG_UNDEFINED);
        assert_eq!(to_externref(f64::from_bits(TAG_NULL)), TAG_NULL);
        assert_eq!(from_externref(TAG_NULL).to_bits(), TAG_NULL);
    }

    fn field(object: f64, value: Option<f64>) -> f64 {
        let scope = crate::gc::RuntimeHandleScope::new();
        let key = scope.root_string_ptr(crate::string::js_string_from_bytes(b"v".as_ptr(), 1));
        let object =
            (object.to_bits() & crate::value::POINTER_MASK) as *mut crate::object::ObjectHeader;
        key.with_const_ptr(|key| match value {
            Some(value) => {
                crate::object::js_object_set_field_by_name(object, key, value);
                value
            }
            None => crate::object::js_object_get_field_by_name(object, key).to_number(),
        })
    }

    #[test]
    fn a_payload_names_its_value_after_a_collection_moves_it() {
        let _nursery = crate::gc::CopyingNurseryTestGuard::new(0);
        let _triggers = crate::gc::GcTriggerThresholdTestGuard::suppress_automatic_triggers();
        let _evacuate = crate::gc::knob_overrides::ForcedEvacuationTestGuard::on();
        let _poison =
            crate::arena::ProtectionModeGuard::set(crate::arena::FromSpaceProtection::PoisonOnly);
        crate::gc::register_runtime_handle_root_scanner_for_tests();
        crate::gc::gc_register_mutable_root_scanner(
            crate::object::shapes::scan_shape_table_rekey_mut,
        );
        crate::gc::gc_register_mutable_root_scanner(crate::object::scan_shape_cache_roots_mut);
        crate::gc::gc_register_mutable_root_scanner(scan_externref_roots);

        // The table is the value's only root once this block ends.
        let (payload, before) = {
            let scope = crate::gc::RuntimeHandleScope::new();
            let object = scope.root_nanbox_f64(crate::value::js_nanbox_pointer(
                crate::object::js_object_alloc(0, 2) as i64,
            ));
            field(object.get_nanbox_f64(), Some(7.0));
            (
                to_externref(object.get_nanbox_f64()),
                object.get_nanbox_f64().to_bits(),
            )
        };
        crate::gc::js_gc_collect();
        let after = from_externref(payload);
        assert_ne!(
            after.to_bits(),
            before,
            "the forced evacuation moved the value"
        );
        assert_eq!(field(after, None), 7.0);
        // The moved value is found again under its new bits.
        assert_eq!(to_externref(after), payload);
    }
}
