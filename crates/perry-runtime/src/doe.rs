//! EXPERIMENT BRANCH ONLY: run-time switches of a designed experiment.
//!
//! One build carries every factor. `PERRY_DOE=name,name` turns factors on;
//! without it all are off and the program behaves as main does. A name that
//! is not a factor ends the program, so a misspelt treatment is never measured
//! as the baseline.

use std::sync::atomic::{AtomicU32, Ordering};

/// `coarsetime`: a connection's timer moves only when a limit comes sooner,
/// its limits are points in time, and the `Date` text is kept for its second.
pub const COARSE_TIME: u32 = 1 << 18;
/// `tailjoin`: `end()` sends the held chunk and the end marker in one write.
pub const TAIL_JOIN: u32 = 1 << 19;
/// `pollfast`: macOS polls without a wait through `kevent64`. The turnloop
/// copy in third_party reads the same variable itself.
pub const POLL_FAST: u32 = 1 << 20;
const FACTORS: &[(&str, u32)] = &[
    ("coarsetime", COARSE_TIME),
    ("tailjoin", TAIL_JOIN),
    ("pollfast", POLL_FAST),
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

/// [`on`] for the http crate, which links the runtime by symbol only.
#[unsafe(no_mangle)]
pub extern "C" fn js_doe_on(factor: u32) -> bool {
    on(factor)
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
