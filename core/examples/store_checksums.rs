//! Approves how the chickens look now: stores the checksum of every test picture
//! in `core/tests/picture_set/checksums.txt`. Look at the new pictures with
//! `floxxy-studio` first.
//!
//! ```sh
//! cargo run --release -p floxxy-core --example store_checksums
//! ```
//!
//! This is the only thing that writes that file. The tests only read it.

#[path = "../tests/picture_set/mod.rs"]
mod picture_set;

use std::process::ExitCode;

const STORED: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/picture_set/checksums.txt"
);

fn main() -> ExitCode {
    if std::env::var_os("CI").is_some() {
        eprintln!("checksums are approved by a person, not by an automatic check");
        return ExitCode::FAILURE;
    }
    let before = std::fs::read_to_string(STORED).unwrap_or_default();
    let now = picture_set::list();
    let changed: Vec<&str> = now
        .lines()
        .filter(|line| !before.lines().any(|old| old == *line))
        .collect();
    for line in &changed {
        println!("{line}");
    }
    if let Err(error) = std::fs::write(STORED, &now) {
        eprintln!("cannot write {STORED}: {error}");
        return ExitCode::FAILURE;
    }
    println!("{} of {} are new", changed.len(), now.lines().count());
    ExitCode::SUCCESS
}
