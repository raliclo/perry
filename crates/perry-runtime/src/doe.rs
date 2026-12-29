//! EXPERIMENT BRANCH ONLY: run-time switches of a designed experiment.
//!
//! One build carries every factor. `PERRY_DOE=name,name` turns factors on;
//! without it all are off and the program behaves as main does. A name that
//! is not a factor ends the program, so a misspelt treatment is never measured
//! as the baseline.

use std::sync::atomic::{AtomicU32, Ordering};

/// `instplain`: a plain object is no instance of a builtin constructor.
pub const INST_PLAIN: u32 = 1 << 12;
/// `instarray`: the same for a plain array.
pub const INST_ARRAY: u32 = 1 << 13;
/// `classnew`: `new` of a class value runs the constructor its site resolved.
pub const CLASS_NEW: u32 = 1 << 14;
const FACTORS: &[(&str, u32)] = &[
    ("instplain", INST_PLAIN),
    ("instarray", INST_ARRAY),
    ("classnew", CLASS_NEW),
];

/// Set once the switches are read; never a factor.
const READ: u32 = 1 << 31;

static BITS: AtomicU32 = AtomicU32::new(0);

/// Whether the factor is on. One relaxed load and a test after the first call.
#[inline(always)]
pub fn on(factor: u32) -> bool {
    let bits = match BITS.load(Ordering::Relaxed) {
        0 => read(),
        bits => bits,
    };
    bits & factor != 0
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
