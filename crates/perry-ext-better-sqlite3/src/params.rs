//! Binding a call's arguments to a statement's parameters, by better-sqlite3's
//! rules: arguments and the elements of array arguments fill the anonymous
//! parameters in order, one plain object fills the named ones, and the count
//! must match. A value SQLite has no type for throws.

use perry_ffi::{alloc_string, ArrayHeader, JsValue, TransientRootScope};
use rusqlite::types::Value as SqliteValue;

use crate::error::Failure;

unsafe extern "C" {
    fn js_array_is_array(value: f64) -> f64;
    fn js_is_symbol(value: f64) -> i32;
    fn js_util_types_is_array_buffer_view(value: f64) -> f64;
    fn js_util_types_is_data_view(value: f64) -> f64;
}
unsafe extern "C-unwind" {
    fn js_dyn_index_get(value: f64, index: f64) -> f64;
    fn js_object_get_prototype_of(value: f64) -> f64;
    fn js_object_has_own(value: f64, key: f64) -> f64;
}

const BIGINT_TAG: u64 = 0x7FFA;
const POINTER_MASK: u64 = 0x0000_FFFF_FFFF_FFFF;
const TOO_MANY: &str = "Too many parameter values were provided";

fn js(value: f64) -> JsValue {
    JsValue::from_bits(value.to_bits())
}

fn bits(value: JsValue) -> f64 {
    f64::from_bits(value.bits())
}

/// The values of a statement's parameters in index order. `names` holds each
/// parameter's name without its prefix, or `None` for an anonymous one.
///
/// Reading an argument can run a getter, so no lock may be held.
///
/// # Safety
/// `args` is null, the bits of an absent argument, or a live array.
pub(crate) unsafe fn bind(
    names: &[Option<String>],
    args: *const ArrayHeader,
) -> Result<Vec<SqliteValue>, Failure> {
    let scope = TransientRootScope::enter();
    let count = unsafe { argument_count(args) };
    let args = scope.root_addr(args as i64);
    let mut binder = Binder {
        names,
        values: vec![SqliteValue::Null; names.len()],
        index: 0,
        bound: 0,
    };
    let mut named = false;
    for i in 0..count {
        let scope = TransientRootScope::enter();
        let arg = unsafe { perry_ffi::js_array_get(args.get() as *const ArrayHeader, i) };
        let arg = scope.root_nanbox(bits(arg));
        if js(unsafe { js_array_is_array(arg.get()) }).to_bool() {
            let length = unsafe { perry_ffi::runtime_get(arg.get(), b"length") };
            for j in 0..js(length).to_number() as u32 {
                binder.anonymous(js(unsafe { js_dyn_index_get(arg.get(), f64::from(j)) }))?;
            }
            continue;
        }
        if is_object(arg.get()) {
            if is_plain(arg.get()) {
                if named {
                    return Err(Failure::Type(
                        "You cannot specify named parameters in two different objects",
                    ));
                }
                named = true;
                binder.object(&arg)?;
                continue;
            }
            if names.iter().any(Option::is_some) {
                return Err(Failure::Type(
                    "Named parameters can only be passed within plain objects",
                ));
            }
        }
        binder.anonymous(js(arg.get()))?;
    }
    if binder.bound < names.len() {
        if !named && names.iter().any(Option::is_some) {
            return Err(Failure::Type("Missing named parameters"));
        }
        return Err(Failure::Range(
            "Too few parameter values were provided".into(),
        ));
    }
    Ok(binder.values)
}

/// The number of arguments in the array a call packs them into.
///
/// # Safety
/// As [`bind`].
pub(crate) unsafe fn argument_count(args: *const ArrayHeader) -> u32 {
    if args.is_null() || (args as usize as u64) >> 48 != 0 {
        return 0;
    }
    unsafe { perry_ffi::js_array_length(args) }
}

struct Binder<'a> {
    names: &'a [Option<String>],
    values: Vec<SqliteValue>,
    /// One past the last anonymous parameter filled.
    index: usize,
    bound: usize,
}

impl Binder<'_> {
    fn anonymous(&mut self, value: JsValue) -> Result<(), Failure> {
        while matches!(self.names.get(self.index), Some(Some(_))) {
            self.index += 1;
        }
        let value = parameter_value(value)?;
        let Some(slot) = self.values.get_mut(self.index) else {
            return Err(Failure::Range(TOO_MANY.into()));
        };
        *slot = value;
        self.index += 1;
        self.bound += 1;
        Ok(())
    }

    fn object(&mut self, object: &perry_ffi::TransientRootedNanbox) -> Result<(), Failure> {
        for (index, name) in self.names.iter().enumerate() {
            let Some(name) = name else { continue };
            let key = bits(JsValue::from_string_ptr(alloc_string(name).as_raw()));
            if !js(unsafe { js_object_has_own(object.get(), key) }).to_bool() {
                return Err(Failure::Range(format!(
                    "Missing named parameter \"{name}\""
                )));
            }
            let value = perry_ffi::object_field_by_name(js(object.get()), name);
            self.values[index] = parameter_value(value)?;
            self.bound += 1;
        }
        Ok(())
    }
}

/// An object that is no Buffer, typed array or DataView.
fn is_object(value: f64) -> bool {
    js(value).is_reference() && unsafe { js_is_symbol(value) } == 0 && !is_view(value)
}

fn is_view(value: f64) -> bool {
    js(unsafe { js_util_types_is_array_buffer_view(value) }).to_bool()
}

/// An object whose prototype is null or the top of a prototype chain. A
/// native handle, such as a Database, is none.
fn is_plain(value: f64) -> bool {
    if js(value).is_handle() {
        return false;
    }
    let prototype = unsafe { js_object_get_prototype_of(value) };
    js(prototype).is_null() || js(unsafe { js_object_get_prototype_of(prototype) }).is_null()
}

/// The SQLite value a JS value binds.
fn parameter_value(value: JsValue) -> Result<SqliteValue, Failure> {
    if value.is_null() || value.is_undefined() {
        return Ok(SqliteValue::Null);
    }
    // An ASCII string of up to five bytes is inline, without a heap header.
    if value.is_string() {
        let text = unsafe { perry_ffi::JsString::from_raw(value.as_string_ptr()) };
        return Ok(SqliteValue::Text(well_formed(
            perry_ffi::read_bytes(text).unwrap_or_default(),
        )));
    }
    if let Some(text) = value.to_owned_string() {
        return Ok(SqliteValue::Text(text));
    }
    if value.bits() >> 48 == BIGINT_TAG {
        let limbs = perry_ffi::read_bigint_limbs((value.bits() & POINTER_MASK) as *const _);
        return match limbs.as_deref().and_then(limbs_to_i64) {
            Some(n) => Ok(SqliteValue::Integer(n)),
            None => Err(Failure::Range(
                "The bound string, buffer, or bigint is too big".into(),
            )),
        };
    }
    if value.is_number() {
        // A Number is a REAL, whole or not: a column of INTEGER affinity
        // stores 5.0 as 5, and `? / 2` divides as JS does.
        return Ok(SqliteValue::Real(value.to_number()));
    }
    if value.is_reference() && is_view(bits(value)) {
        if js(unsafe { js_util_types_is_data_view(bits(value)) }).to_bool() {
            return Err(Failure::Plain("Invalid argument"));
        }
        // The view of a detached buffer has no bytes.
        return Ok(SqliteValue::Blob(perry_ffi::bytes::no_gc(|scope| {
            perry_ffi::bytes::borrow(value, scope).map_or(Vec::new(), <[u8]>::to_vec)
        })));
    }
    Err(Failure::Type(
        "SQLite3 can only bind numbers, strings, bigints, buffers, and null",
    ))
}

/// The text of a string's bytes, with one U+FFFD for each lone surrogate. The
/// runtime stores one as the three bytes `ED A0..BF xx`.
fn well_formed(mut bytes: &[u8]) -> String {
    let mut text = String::with_capacity(bytes.len());
    loop {
        let error = match std::str::from_utf8(bytes) {
            Ok(rest) => {
                text.push_str(rest);
                return text;
            }
            Err(error) => error,
        };
        let (valid, rest) = bytes.split_at(error.valid_up_to());
        text.push_str(&String::from_utf8_lossy(valid));
        text.push(char::REPLACEMENT_CHARACTER);
        let bad = match rest {
            [0xED, 0xA0..=0xBF, 0x80..=0xBF, ..] => 3,
            _ => error.error_len().unwrap_or(rest.len()),
        };
        bytes = &rest[bad..];
    }
}

/// A little-endian two's-complement integer, when an `i64` holds it.
fn limbs_to_i64(limbs: &[u64]) -> Option<i64> {
    let (low, rest) = limbs.split_first()?;
    let value = *low as i64;
    let sign = if value < 0 { u64::MAX } else { 0 };
    rest.iter().all(|limb| *limb == sign).then_some(value)
}

#[cfg(test)]
#[path = "params_tests.rs"]
mod tests;
