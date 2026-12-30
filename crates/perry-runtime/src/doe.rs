//! EXPERIMENT BRANCH ONLY: run-time switches of a designed experiment.
//!
//! One build carries every factor. `PERRY_DOE=name,name` turns factors on;
//! without it all are off and the program behaves as main does. A name that
//! is not a factor ends the program, so a misspelt treatment is never measured
//! as the baseline.

use std::sync::atomic::{AtomicU32, Ordering};

/// `primsym`: a conversion asks the layouts for `@@toPrimitive`.
pub const PRIM_SYM: u32 = 1 << 12;
/// `primmeth`: a conversion asks the layouts for `valueOf` and `toString`.
pub const PRIM_METH: u32 = 1 << 13;
/// `fnchain`: `x instanceof F` asks the shapes of the chain first.
pub const FN_CHAIN: u32 = 1 << 14;
const FACTORS: &[(&str, u32)] = &[
    ("primsym", PRIM_SYM),
    ("primmeth", PRIM_METH),
    ("fnchain", FN_CHAIN),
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
