//! EXPERIMENT BRANCH ONLY: run-time switches of a designed experiment.
//!
//! One build carries every factor. `PERRY_DOE=name,name` turns factors on;
//! without it all are off and the program behaves as main does. A name that
//! is not a factor ends the program, so a misspelt treatment is never measured
//! as the baseline.
//!
//! To add a factor: one line in [`FACTORS`], then `if crate::doe::on(crate::doe::NAME)`
//! at the place it changes. A crate without `perry-runtime` declares
//! `extern "C" { fn perry_doe_bits() -> u32; }` and tests the same bit.

use crate::object::layout_probe::site_memo::ReadSiteMemo;
use std::sync::atomic::{AtomicU32, Ordering};

macro_rules! factors {
    ($($name:ident = $bit:literal, $text:literal;)*) => {
        $(pub const $name: u32 = 1 << $bit;)*
        const FACTORS: &[(&str, u32)] = &[$(($text, $name)),*];
    };
}

factors! {
    APPEND = 0, "append";
    PROPERTY = 1, "property";
    HTTP_BASE = 2, "httpbase";
    INSTANCEOF = 3, "instanceof";
    STREAM_WIRE = 4, "streamwire";
    READ_STREAM = 5, "readstream";
    FETCH_OWNER = 6, "fetchowner";
    STREAM_STATE = 7, "streamstate";
    // 6 and 7 belong to other branches of the experiment.
    STR_LOOP = 8, "strloop";
}

/// Set once the switches are read; never a factor.
const READ: u32 = 1 << 31;

static BITS: AtomicU32 = AtomicU32::new(0);

/// Whether the factor is on. One relaxed load and a test after the first call.
#[inline(always)]
pub fn on(factor: u32) -> bool {
    bits() & factor != 0
}

#[inline(always)]
fn bits() -> u32 {
    match BITS.load(Ordering::Relaxed) {
        0 => read(),
        bits => bits,
    }
}

#[cold]
#[inline(never)]
fn read() -> u32 {
    let text = std::env::var("PERRY_DOE").unwrap_or_default();
    let bits = parse(&text).unwrap_or_else(|name| {
        eprintln!("PERRY_DOE: unknown factor {name:?}");
        std::process::exit(64);
    });
    BITS.store(bits | READ, Ordering::Relaxed);
    bits | READ
}

fn parse(text: &str) -> Result<u32, &str> {
    text.split(',')
        .filter(|name| !name.is_empty())
        .try_fold(0, |bits, name| {
            let factor = FACTORS.iter().find(|(text, _)| *text == name).ok_or(name)?;
            Ok(bits | factor.1)
        })
}

/// The value of a self-append (`x += s`) in an operand that no one uses:
/// main marks it as held, so the next append copies the whole string. The
/// factor leaves it to its one owner, as a statement append does.
#[cfg(not(test))]
#[unsafe(no_mangle)]
pub extern "C" fn js_doe_unused_append_value(value: f64) {
    if !on(APPEND) {
        crate::string::js_string_addref_if_heap_string(value);
    }
}

/// What one property read `x.name` of an unknown receiver owns when the
/// factor is on: the shapes it met and where the value was.
#[repr(C)]
pub struct PropertySite {
    memo: ReadSiteMemo,
    /// How often the site learned a shape. Past [`LEARN`] it keeps what it
    /// has, so a site that meets many shapes does not learn for ever.
    learned: AtomicU32,
}

const LEARN: u32 = 8;

impl PropertySite {
    /// May the site learn the shape of `obj`? Counts the attempt.
    #[inline(always)]
    fn learns(&self) -> bool {
        let n = self.learned.load(Ordering::Relaxed);
        if n < LEARN {
            self.learned.store(n + 1, Ordering::Relaxed);
        }
        n < LEARN
    }
}

/// `perry_probe_get` of a site that owns a [`PropertySite`]: the site's memo
/// answers first, then the probe, whose data answer the site learns.
///
/// # Safety
/// As `perry_probe_get`; `site` is this site's zeroed static storage.
#[cfg(not(test))]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn perry_doe_probe_get(
    dir: *const u8,
    obj_biased: i64,
    key_bits: u64,
    hash: u64,
    site: *const PropertySite,
) -> f64 {
    use crate::object::layout_probe::{perry_probe_get, site_memo};
    if !on(PROPERTY) {
        return perry_probe_get(dir, obj_biased, key_bits, hash);
    }
    let site = &*site;
    let obj = (obj_biased as usize).wrapping_add(perry_abi::RECEIVER_HANDLE_FLOOR)
        as *const crate::object::ObjectHeader;
    match site_memo::lookup(dir, obj, &site.memo) {
        Some(site_memo::Answer::Data(bits)) => return f64::from_bits(bits),
        // The complete read calls the getter: it may collect, this may not.
        Some(site_memo::Answer::Getter(_)) => return f64::from_bits(crate::value::TAG_HOLE),
        None => {}
    }
    let value = perry_probe_get(dir, obj_biased, key_bits, hash);
    if value.to_bits() != crate::value::TAG_HOLE && site.learns() {
        site_memo::collect(dir, obj, key_bits, hash, &site.memo);
    }
    value
}

/// `js_object_get_field_value` of the same site: the memo also names a getter.
///
/// # Safety
/// As `js_object_get_field_value`; `site` as for [`perry_doe_probe_get`].
#[cfg(not(test))]
#[unsafe(no_mangle)]
pub unsafe extern "C-unwind" fn js_doe_get_field_value(
    obj_bits: i64,
    key: *const crate::StringHeader,
    site_id: u64,
    site: *const PropertySite,
) -> f64 {
    use crate::object::field_get_set::{js_object_get_field_value, js_object_get_field_value_site};
    let bits = obj_bits as u64;
    let object = bits >> 48 == crate::value::POINTER_TAG >> 48
        && crate::value::addr_class::is_above_handle_band(
            (bits & crate::value::POINTER_MASK) as usize,
        );
    if !on(PROPERTY) || !object {
        return js_object_get_field_value(obj_bits, key, site_id);
    }
    let owned = &*site;
    let known = {
        let obj = (bits & crate::value::POINTER_MASK) as *const crate::object::ObjectHeader;
        let dir = crate::object::shapes::ordinary_dir_addr();
        crate::object::layout_probe::site_memo::lookup(dir, obj, &owned.memo).is_some()
    };
    if known || owned.learns() {
        return js_object_get_field_value_site(
            obj_bits,
            key,
            site_id,
            std::ptr::addr_of!(owned.memo).cast_mut(),
        );
    }
    js_object_get_field_value(obj_bits, key, site_id)
}

/// The switches for crates that do not depend on `perry-runtime`.
#[unsafe(no_mangle)]
pub extern "C" fn perry_doe_bits() -> u32 {
    bits()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_become_bits_and_a_wrong_name_is_refused() {
        assert_eq!(parse(""), Ok(0));
        assert_eq!(parse("append"), Ok(APPEND));
        assert_eq!(parse("instanceof,property"), Ok(INSTANCEOF | PROPERTY));
        assert_eq!(parse("append,typo"), Err("typo"));
        assert!(FACTORS.iter().all(|(_, bit)| bit & READ == 0));
    }
}
