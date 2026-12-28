//! Run-time switches of the experiment `doe/re10-1229`: `PERRY_DOE=cursor,rxsite`.
//! An unknown name ends the program. Never part of a pull request.
use std::sync::atomic::{AtomicU8, Ordering};

pub(crate) const CURSOR: u8 = 1;
pub(crate) const RXSITE: u8 = 2;
const KNOWN: u8 = 0x80;

static MASK: AtomicU8 = AtomicU8::new(0);

#[inline(always)]
pub(crate) fn on(bit: u8) -> bool {
    let mask = MASK.load(Ordering::Relaxed);
    (if mask == 0 { read() } else { mask }) & bit != 0
}

#[cold]
#[inline(never)]
fn read() -> u8 {
    let mut mask = KNOWN;
    for name in std::env::var("PERRY_DOE").unwrap_or_default().split(',') {
        mask |= match name {
            "" => 0,
            "cursor" => CURSOR,
            "rxsite" => RXSITE,
            other => {
                eprintln!("PERRY_DOE: unknown factor {other}");
                std::process::exit(97);
            }
        };
    }
    MASK.store(mask, Ordering::Relaxed);
    mask
}
