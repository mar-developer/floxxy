#![cfg_attr(windows, windows_subsystem = "windows")]
#![cfg_attr(not(windows), allow(dead_code))]

mod grid;
mod interface;
mod model;
mod raster;
mod refresh;
mod simulation;
use simulation::Engine;

#[cfg(windows)]
mod desktop;

#[cfg(windows)]
fn main() {
    if let Err(error) = desktop::run() {
        desktop::report_error(&error.to_string());
        std::process::exit(1);
    }
}

#[cfg(not(windows))]
fn main() {
    eprintln!("floxxy-windows only runs on Windows.");
    std::process::exit(1);
}
