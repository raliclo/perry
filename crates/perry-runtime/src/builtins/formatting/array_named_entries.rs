//! The own enumerable non-index properties of a plain Array, which Node's
//! `util.inspect` prints after the elements as `key: value`: a regexp match
//! array's `index`, `input` and `groups`, or any expando.

use super::value_repr::ArrayEntry;

/// # Safety
///
/// `arr` is a live, forwarding-resolved plain Array.
pub(super) unsafe fn array_named_entries(
    arr: *const crate::array::ArrayHeader,
    depth: usize,
) -> Vec<ArrayEntry> {
    // An index key of a sparse Array is an element, already printed.
    let names = crate::array::array_named_property_enumeration_names(arr, true, u32::MAX);
    let mut parts = Vec::with_capacity(names.len());
    for name in names {
        if crate::object::is_internal_runtime_key(&name) {
            continue;
        }
        let rendered =
            if let Some(acc) = crate::object::get_accessor_descriptor(arr as usize, &name) {
                super::format_accessor_property(acc, depth)
            } else {
                // Rendering a value can run an inspect hook that deletes a later key.
                let Some(value) = crate::array::array_named_property_get_by_name(arr, &name) else {
                    continue;
                };
                super::format_jsvalue_for_json(value, depth + 1)
            };
        let key = super::format_inspect_property_key(&name);
        parts.push(ArrayEntry::new(format!("{key}: {rendered}"), false));
    }
    parts
}

#[cfg(test)]
mod tests {
    use super::super::format_jsvalue;

    fn string(s: &str) -> f64 {
        crate::value::js_nanbox_string(crate::string::js_string_from_bytes(
            s.as_ptr(),
            s.len() as u32,
        ) as i64)
    }

    #[test]
    fn inspect_prints_an_arrays_named_properties_after_its_elements() {
        let mut arr = crate::array::js_array_alloc(1);
        arr = crate::array::js_array_push_f64(arr, string("a"));
        for (name, value) in [("index", 1.0), ("input", string("xa"))] {
            let key = crate::string::js_string_from_bytes(name.as_ptr(), name.len() as u32);
            arr = unsafe { crate::array::array_named_property_set(arr, key, value) };
        }
        let value = crate::value::js_nanbox_pointer(arr as i64);
        assert_eq!(format_jsvalue(value, 0), "[ 'a', index: 1, input: 'xa' ]");
        let outer = crate::array::js_array_alloc(1);
        let outer = crate::array::js_array_push_f64(outer, value);
        assert_eq!(
            format_jsvalue(crate::value::js_nanbox_pointer(outer as i64), 0),
            "[ [ 'a', index: 1, input: 'xa' ] ]"
        );
    }
}
