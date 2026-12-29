//! EXPERIMENT BRANCH ONLY: run-time switches of a designed experiment.
//!
//! One build carries every factor. `PERRY_DOE=name,name` turns factors on;
//! without it all are off and the program behaves as main does. A name that
//! is not a factor ends the program, so a misspelt treatment is never measured
//! as the baseline.

use std::sync::atomic::{AtomicU32, Ordering};

macro_rules! factors {
    ($($name:ident = $bit:literal, $text:literal;)*) => {
        $(pub const $name: u32 = 1 << $bit;)*
        const FACTORS: &[(&str, u32)] = &[$(($text, $name)),*];
    };
}

// Bits 0 to 8 were given out in earlier rounds.
factors! {
    VIEW_CALL = 9, "viewcall";
    SHARED_NAME = 10, "sharedname";
    SPREAD_CALL = 11, "spreadcall";
}

/// Set once the switches are read; never a factor.
const READ: u32 = 1 << 31;

static BITS: AtomicU32 = AtomicU32::new(0);

/// Whether the factor is on. One relaxed load and a test after the first call.
#[inline(always)]
pub fn on(factor: u32) -> bool {
    bits() & factor != 0
}

/// [`on`] for a GC leaf: reads the switches nowhere, so it answers "off" until
/// [`on`] has been asked once (every program asks at its first by-name call).
#[inline(always)]
pub fn known_on(factor: u32) -> bool {
    BITS.load(Ordering::Relaxed) & factor != 0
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_become_bits_and_a_wrong_name_is_refused() {
        assert_eq!(parse(""), Ok(0));
        assert_eq!(parse("viewcall"), Ok(VIEW_CALL));
        assert_eq!(
            parse("spreadcall,sharedname"),
            Ok(SPREAD_CALL | SHARED_NAME)
        );
        assert_eq!(parse("viewcall,typo"), Err("typo"));
        assert!(FACTORS.iter().all(|(_, bit)| bit & READ == 0));
    }
}
