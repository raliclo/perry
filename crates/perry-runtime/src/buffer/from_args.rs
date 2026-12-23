//! `Buffer.from(value, encodingOrOffset, length)` with the arguments as the
//! program wrote them (node's `lib/buffer.js`). What the second and third one
//! mean depends on the value: an encoding for text, a window for an
//! ArrayBuffer, nothing for anything else.

use super::*;
use crate::gc::{RuntimeHandle, RuntimeHandleScope};
use crate::value::{js_nanbox_get_pointer, js_nanbox_pointer, JSValue, TAG_TRUE, TAG_UNDEFINED};

pub(super) enum Rest<'a> {
    /// An internal caller that has the encoding already.
    Encoding(i32),
    Values(&'a RuntimeHandle<'a>, &'a RuntimeHandle<'a>),
}

#[unsafe(no_mangle)]
pub extern "C" fn js_buffer_from(value: f64, second: f64, third: f64) -> *mut BufferHeader {
    let scope = RuntimeHandleScope::new();
    let second = scope.root_nanbox_f64(second);
    let third = scope.root_nanbox_f64(third);
    super::from::from_value(value, &Rest::Values(&second, &third))
}

impl Rest<'_> {
    /// node: anything but a non-empty string means utf8; an unknown name throws.
    pub(super) fn encoding(&self) -> i32 {
        let name = match self {
            Rest::Encoding(tag) => return *tag,
            Rest::Values(second, _) => second.get_nanbox_f64(),
        };
        if !JSValue::from_bits(name.to_bits()).is_any_string()
            || crate::value::js_is_truthy(name) == 0
        {
            return 0;
        }
        if js_buffer_is_encoding(name) == 0 {
            crate::object::buffer_dispatch::throw_unknown_encoding(name);
        }
        js_encoding_tag_from_value(name)
    }

    /// node's `fromArrayBuffer`: a view over the window the arguments name.
    pub(super) fn view_of(&self, array_buffer: f64) -> *mut BufferHeader {
        let Rest::Values(second, third) = self else {
            return js_buffer_from_arraybuffer_slice(array_buffer.to_bits() as i64, 0, -1);
        };
        let scope = RuntimeHandleScope::new();
        let source = scope.root_nanbox_f64(array_buffer);
        let offset = number_or_zero(second.get_nanbox_f64());
        let addr = js_nanbox_get_pointer(source.get_nanbox_f64()) as usize;
        // SAFETY: `from_value` found an ArrayBuffer at this address.
        let size = unsafe { super::store::validated_length(addr) } as f64;
        let available = size - offset;
        if available < 0.0 {
            throw_outside("offset");
        }
        let length = if third.get_nanbox_f64().to_bits() == TAG_UNDEFINED {
            size - offset.trunc()
        } else {
            let length = number_or_zero(third.get_nanbox_f64()).max(0.0);
            if length > available {
                throw_outside("length");
            }
            length
        };
        if offset <= -1.0 {
            let message = format!(
                "Start offset {} is outside the bounds of the buffer",
                offset.trunc()
            );
            let message = js_string_from_bytes(message.as_ptr(), message.len() as u32);
            crate::exception::throw_core(crate::error::CoreError::range_error(message));
        }
        js_buffer_from_arraybuffer_slice(
            source.get_nanbox_f64().to_bits() as i64,
            offset as i32,
            length as i32,
        )
    }
}

fn number_or_zero(value: f64) -> f64 {
    if value.to_bits() == TAG_UNDEFINED {
        return 0.0;
    }
    let number = crate::builtins::js_number_coerce(value);
    if number.is_nan() {
        0.0
    } else {
        number
    }
}

fn throw_outside(name: &str) -> ! {
    let message = format!("\"{name}\" is outside of buffer bounds");
    super::numeric::throw_range_error_code(b"ERR_BUFFER_OUT_OF_BOUNDS", message.as_bytes())
}

/// The elements of a typed array or a proxy, each as a byte (`TypedArray.set`).
/// `None` for a proxy without a `length`.
pub(super) fn from_elements(source: &RuntimeHandle<'_>) -> Option<*mut BufferHeader> {
    let length = get(source, b"length");
    if length.to_bits() == TAG_UNDEFINED {
        return None;
    }
    let length = JSValue::from_bits(length.to_bits());
    let length = if length.is_number() {
        length.to_number().max(0.0).min(u32::MAX as f64) as u32
    } else {
        0
    };
    let scope = RuntimeHandleScope::new();
    let mut bytes = Vec::new();
    for i in 0..length {
        let element = crate::value::js_dyn_index_get(source.get_nanbox_f64(), f64::from(i));
        if JSValue::from_bits(element.to_bits()).is_bigint() {
            crate::typedarray_hook_slots::bigint::throw_bigint_number_mix();
        }
        let element = scope.root_nanbox_f64(element);
        bytes.push(super::from::buffer_byte_from_js_value(
            element.get_nanbox_f64(),
        ));
    }
    let buf = super::pool::copy(length);
    unsafe {
        super::store::set_length(buf as usize, length);
    }
    super::bytes::no_gc(|scope| unsafe {
        super::bytes::bytes_mut(js_nanbox_pointer(buf as i64), scope)
            .unwrap()
            .copy_from_slice(&bytes);
    });
    Some(buf)
}

/// What node's `fromObject` takes besides array-likes: an object over an
/// ArrayBuffer without a `length` (a DataView) gives an empty Buffer, and
/// `{ type: "Buffer", data: [...] }` is the form `buffer.toJSON()` writes.
pub(super) fn from_other_object(source: &RuntimeHandle<'_>) -> Option<*mut BufferHeader> {
    let backing = JSValue::from_bits(get(source, b"buffer").to_bits());
    if backing.is_pointer() {
        let addr = backing.as_pointer::<u8>() as usize;
        if !crate::value::addr_class::is_handle_band(addr) && is_any_array_buffer(addr) {
            return Some(super::pool::copy(0));
        }
    }
    let kind = JSValue::from_bits(get(source, b"type").to_bits());
    if !kind.is_any_string()
        || crate::object::buffer_dispatch::encoding_name(f64::from_bits(kind.bits())) != "Buffer"
    {
        return None;
    }
    let data = get(source, b"data");
    (crate::array::js_array_is_array(data).to_bits() == TAG_TRUE)
        .then(|| js_buffer_from_value(data.to_bits() as i64, 0))
}

fn get(source: &RuntimeHandle<'_>, name: &'static [u8]) -> f64 {
    // SAFETY: a property read on a live value with a static name.
    unsafe {
        crate::value::js_get_property(
            source.get_nanbox_f64(),
            name.as_ptr() as i64,
            name.len() as i64,
        )
    }
}
