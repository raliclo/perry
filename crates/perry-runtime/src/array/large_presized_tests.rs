//! Regression coverage for #9371: a large `new Array(length)` keeps a small
//! initial backing store, but writes at the dense frontier must grow that
//! store instead of accumulating numeric keys in the named-property table.

use super::*;

// #9201: named properties travel WITH the array
// (`named_props.rs`): growth re-reserves the front slot and carries the pairs
// pointer, so the property must survive a grow without any rekey.
#[test]
fn growth_rekeys_named_property_owner() {
    let _global = crate::gc::global_side_table_test_lock();
    unsafe {
        const NAME: &str = "__perry_test_9201_expando__";
        let key = crate::string::js_string_from_bytes(NAME.as_ptr(), NAME.len() as u32);
        let mut arr = js_array_alloc(3);
        arr = js_array_push_f64(arr, 1.0);
        arr = js_array_push_f64(arr, 2.0);
        arr = js_array_push_f64(arr, 3.0);

        assert!(!crate::array::array_has_named_layout(arr));
        let mut arr = array_named_property_set(arr, key, 42.0);
        assert!(crate::array::array_has_named_layout(arr));
        assert!(array_has_named_properties_resolved(arr));
        let (_, pairs, _) = test_named_props_state(arr);
        let old_owner = arr as usize;
        let old_capacity = (*arr).capacity;
        assert_eq!(
            array_named_property_get_by_name(arr, NAME),
            Some(42.0),
            "the expando must exist before growth"
        );

        arr = js_array_set_f64_extend(arr, old_capacity, 99.0);

        assert_ne!(arr as usize, old_owner, "the fixture must grow the array");
        assert!(
            crate::array::array_has_named_layout(arr),
            "growth carries the named layout to the new head"
        );
        assert!(array_has_named_properties_resolved(arr));
        assert_eq!(
            array_named_property_get_by_name(arr, NAME),
            Some(42.0),
            "#9201: growth must preserve the named property"
        );
        assert_eq!(
            test_named_props_state(arr),
            (true, pairs, 1),
            "growth carries the reserve and the same pairs array"
        );
        assert_eq!(
            array_named_property_get_by_name(old_owner as *const ArrayHeader, NAME),
            Some(42.0),
            "the forwarding stub still resolves to the live property"
        );
    }
}

#[test]
fn large_presized_array_grows_its_dense_frontier() {
    unsafe {
        const LENGTH: u32 = 1_200_000;
        let mut arr = js_array_constructor_single(LENGTH as f64);
        assert_eq!((*arr).length, LENGTH);
        assert_eq!((*arr).capacity, MIN_ARRAY_CAPACITY);

        for index in 0..LENGTH {
            let old_capacity = (*arr).capacity;
            arr = js_array_set_f64_extend(arr, index, index as f64 + 0.25);
            if (*arr).capacity != old_capacity {
                assert_eq!(
                    js_array_get_f64(arr, 0),
                    0.25,
                    "growth at index {index} lost the first value (capacity {old_capacity} -> {})",
                    (*arr).capacity
                );
                assert_eq!(
                    js_array_get_f64(arr, index),
                    index as f64 + 0.25,
                    "growth at index {index} lost the current value"
                );
            }
        }

        assert_eq!((*arr).length, LENGTH);
        assert!(
            (*arr).capacity >= LENGTH,
            "sequential in-bounds writes must grow dense storage"
        );
        for index in 0..LENGTH {
            assert_eq!(js_array_get_f64(arr, index), index as f64 + 0.25);
        }
    }
}

#[test]
fn dense_growth_takes_in_the_sparse_indices_it_covers() {
    unsafe {
        let mut arr = js_array_constructor_single(1_000_001.0);
        arr = js_array_set_f64_extend(arr, 500_000, 7.0);
        let capacity = (*arr).capacity;
        assert!(500_000 >= capacity, "fixture must take sparse storage");

        // The next slot is a dense store, whatever lies far behind it.
        arr = js_array_set_f64_extend(arr, capacity, 9.0);
        assert!((*arr).capacity > capacity);
        assert!(array_has_sparse_index_properties_resolved(arr));
        assert_eq!(js_array_get_f64(arr, capacity), 9.0);
        assert_eq!(js_array_get_f64(arr, 500_000), 7.0);

        // The growth that covers the far element moves it into its slot.
        for index in capacity + 1..500_000 {
            arr = js_array_set_f64_extend(arr, index, 1.0);
        }
        assert!((*arr).capacity >= 500_000);
        arr = js_array_set_f64_extend(arr, 500_001, 2.0);
        assert!(!array_has_sparse_index_properties_resolved(arr));
        assert_eq!(js_array_get_f64(arr, 500_000), 7.0);
        assert_eq!((*arr).length, 1_000_001);
    }
}

#[test]
fn fill_covers_a_large_presized_array_without_leaving_its_store() {
    unsafe {
        const LENGTH: u32 = 1_200_000;
        let arr = js_array_constructor_single(LENGTH as f64);
        assert!((*arr).capacity < LENGTH, "fixture must be over-long");

        let filled = js_array_fill(arr, 7.0);

        assert_eq!((*filled).length, LENGTH);
        assert!(
            (*filled).capacity >= LENGTH,
            "fill must make every slot addressable"
        );
        assert_eq!(js_array_get_f64(filled, 0), 7.0);
        assert_eq!(js_array_get_f64(filled, LENGTH / 2), 7.0);
        assert_eq!(js_array_get_f64(filled, LENGTH - 1), 7.0);
        // The pre-fill head forwards to the grown one.
        assert_eq!(js_array_get_f64(arr, LENGTH - 1), 7.0);
    }
}

#[test]
fn fill_range_grows_to_its_end_and_goes_sparse_for_a_far_short_range() {
    unsafe {
        const LENGTH: u32 = 1_200_000;
        let arr = js_array_constructor_single(LENGTH as f64);
        let crossing = js_array_fill_range(arr, 3.0, 2.0, 5000.0);
        assert!((*crossing).capacity >= 5000);
        assert_eq!(
            js_array_get_f64(crossing, 1).to_bits(),
            crate::value::TAG_UNDEFINED
        );
        assert_eq!(js_array_get_f64(crossing, 2), 3.0);
        assert_eq!(js_array_get_f64(crossing, 4999), 3.0);
        assert_eq!(
            js_array_get_f64(crossing, 5000).to_bits(),
            crate::value::TAG_UNDEFINED
        );

        // A short range far past the store is stored sparsely, not as a million holes.
        let far = js_array_fill_range(crossing, 5.0, 1_000_000.0, 1_000_010.0);
        assert!(
            (*far).capacity < 100_000,
            "a short far range must not grow the store"
        );
        assert_eq!(js_array_get_f64(far, 1_000_000), 5.0);
        assert_eq!(js_array_get_f64(far, 1_000_009), 5.0);
        assert_eq!(js_array_get_f64(far, 2), 3.0);
        assert_eq!((*far).length, LENGTH);
    }
}

/// A far element used to send every later in-length write to the named layout,
/// after a search of all of its keys. With the store growing, a full fill makes
/// no named element at all.
#[test]
fn a_far_element_does_not_make_the_rest_of_the_fill_sparse() {
    unsafe {
        const LENGTH: u32 = 1_200_000;
        let mut arr = js_array_constructor_single(LENGTH as f64);
        arr = js_array_set_f64_extend(arr, LENGTH, -1.0);
        assert!(array_has_sparse_index_properties_resolved(arr));
        for index in 0..LENGTH {
            arr = js_array_set_f64_extend(arr, index, index as f64);
        }
        assert_eq!((*arr).length, LENGTH + 1);
        assert!((*arr).capacity > LENGTH);
        assert!(!array_has_named_properties_resolved(arr));
        for index in [0, 1, 999_999, 1_000_000, LENGTH - 1] {
            assert_eq!(js_array_get_f64(arr, index), index as f64);
        }
        assert_eq!(js_array_get_f64(arr, LENGTH), -1.0);
    }
}
