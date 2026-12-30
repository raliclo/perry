//! EXPERIMENT BRANCH ONLY: run-time switches of a designed experiment.
//!
//! One build carries every factor. `PERRY_DOE=name,name` turns factors on;
//! without it all are off and the program behaves as main does. A name that
//! is not a factor ends the program, so a misspelt treatment is never measured
//! as the baseline.

use std::sync::atomic::{AtomicU32, Ordering};

/// `jsonvalid`: a string whose header proves UTF-8 is copied unvalidated.
pub const JSON_VALID: u32 = 1 << 15;
/// `sendlean`: `setHeader` and `end(body)` on a response without native state.
pub const SEND_LEAN: u32 = 1 << 16;
/// `jsonscan`: finished JSON text is not validated, only counted.
pub const JSON_SCAN: u32 = 1 << 17;
const FACTORS: &[(&str, u32)] = &[
    ("jsonvalid", JSON_VALID),
    ("sendlean", SEND_LEAN),
    ("jsonscan", JSON_SCAN),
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

/// `sendlean`, for the http crate, which links the runtime by symbol only.
#[unsafe(no_mangle)]
pub extern "C" fn js_doe_send_lean() -> bool {
    on(SEND_LEAN)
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
