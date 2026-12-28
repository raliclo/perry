//! Experiment switches (never shipped): `PERRY_DOE` is a list of letters.
static BITS: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
pub fn on(letter: u8) -> bool {
    let bits = *BITS.get_or_init(|| {
        std::env::var("PERRY_DOE")
            .unwrap_or_default()
            .bytes()
            .fold(0, |m, b| m | 1 << (b & 31))
    });
    bits & (1 << (letter & 31)) != 0
}
