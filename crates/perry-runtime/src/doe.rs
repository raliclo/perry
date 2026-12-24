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

use std::sync::atomic::{AtomicU32, Ordering};

macro_rules! factors {
    ($($name:ident = $bit:literal, $text:literal;)*) => {
        $(pub const $name: u32 = 1 << $bit;)*
        const FACTORS: &[(&str, u32)] = &[$(($text, $name)),*];
    };
}

factors! {
    FS_WORKERS = 0, "fsworkers";
    PATH_CACHE = 1, "pathcache";
    HTTP_BASE = 2, "httpbase";
    PROPERTY = 3, "property";
    IDLE_MEMORY = 4, "idlememory";
    APPEND = 5, "append";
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
        assert_eq!(parse("pathcache"), Ok(PATH_CACHE));
        assert_eq!(parse("fsworkers,property"), Ok(FS_WORKERS | PROPERTY));
        assert_eq!(parse("fsworkers,typo"), Err("typo"));
        assert!(FACTORS.iter().all(|(_, bit)| bit & READ == 0));
    }
}
