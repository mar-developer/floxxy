//! The set of test pictures as a WebAssembly module, to check that a browser
//! draws the same chickens. Run it with `scripts/check-browser-pictures.sh`.

#[path = "../tests/motion.rs"]
mod motion;
#[path = "../tests/picture_set/mod.rs"]
mod picture_set;

/// Draws the set and returns where its list of checksums starts in memory. The
/// first four bytes there are the length of the text that follows.
// SAFETY: no other function in the module has this name.
#[unsafe(no_mangle)]
pub extern "C" fn draw_set() -> *const u8 {
    let text = picture_set::list();
    let mut bytes = (text.len() as u32).to_le_bytes().to_vec();
    bytes.extend(text.into_bytes());
    bytes.leak().as_ptr()
}

/// Replay the same pointer samples and compare the complete frame streams
/// against the same references as the native tests.
// SAFETY: no other function in the module has this name.
#[unsafe(no_mangle)]
pub extern "C" fn motion_matches() -> bool {
    motion::hashes() == motion::EXPECTED
}
