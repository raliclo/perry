//! node's `fs.writeSync` and `fs.writeFileSync` size an ArrayBufferView by a
//! [[Get]] of its `byteLength`, so a program accessor runs, as many times as
//! node reads it, and its answer is the length node writes.

/// Whether a [[Get]] of `data.byteLength` could run program code: an own
/// accessor on the view, or a redefined typed-array prototype accessor.
/// Otherwise the view's own size is the answer and no read is observable.
pub(crate) fn byte_length_is_observable(data: f64) -> bool {
    let Some(addr) = crate::typedarray_props::typed_array_addr_from_value(data) else {
        return false;
    };
    crate::typedarray_named::PERRY_TYPED_NAMED_PROPS_INVALIDATED
        .load(std::sync::atomic::Ordering::Acquire)
        != 0
        || crate::object::get_accessor_descriptor(addr, "byteLength").is_some()
}

/// One [[Get]] of `data.byteLength`; a non-number answer counts as 0 bytes.
pub(crate) fn read_byte_length(data: f64) -> f64 {
    let name = b"byteLength";
    let value =
        unsafe { crate::value::js_get_property(data, name.as_ptr() as i64, name.len() as i64) };
    if crate::value::JSValue::from_bits(value.to_bits()).is_number() && !value.is_nan() {
        value
    } else {
        0.0
    }
}

/// node's `validateOffsetLengthWrite`, against a freshly read `byteLength`.
pub(crate) fn validate_offset_length_write(offset: f64, length: f64, data: f64) {
    use crate::validators::{format_range_received, throw_out_of_range};
    let byte_length = read_byte_length(data);
    if offset > byte_length {
        throw_out_of_range(
            "offset",
            &format!("<= {}", format_range_received(byte_length)),
            &format_range_received(offset),
        );
    }
    if length > byte_length - offset {
        throw_out_of_range(
            "length",
            &format!("<= {}", format_range_received(byte_length - offset)),
            &format_range_received(length),
        );
    }
}

/// A copy of `data`'s bytes in `[offset, offset + length)`, clipped to the
/// view: the accessor may answer more than the view holds, and its code may
/// have detached the buffer.
pub(crate) fn view_bytes(data: f64, offset: f64, length: f64) -> Vec<u8> {
    crate::buffer::bytes::no_gc(|scope| {
        let Ok(bytes) = crate::buffer::bytes::bytes(data, scope) else {
            return Vec::new();
        };
        let start = (offset.max(0.0) as usize).min(bytes.len());
        let end = start
            .saturating_add(length.max(0.0) as usize)
            .min(bytes.len());
        bytes[start..end].to_vec()
    })
}
