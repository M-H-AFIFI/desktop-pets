// No console window when started normally.
#![cfg_attr(windows, windows_subsystem = "windows")]
// Off Windows only the tests use the core modules.
#![cfg_attr(not(windows), allow(dead_code))]
// Drawing helpers take a position, a size and a colour; bundling them into
// structs just to please the lint would make the call sites worse.
#![allow(clippy::too_many_arguments)]

mod activity;
mod config;
mod hooks;
mod icon;
mod music;
mod pet;
mod raster;
mod rng;
mod scene;
mod sha256;
mod sound;
mod sprite;
mod version;
#[cfg(windows)]
mod win;

#[cfg(windows)]
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        ["hook", tool, event, ..] => win::hook(tool, event),
        ["hooks"] => win::print_hooks(),
        ["--version" | "-V"] => win::print(&format!("desktop-pets {}\n", env!("CARGO_PKG_VERSION"))),
        _ => win::run(),
    }
}

#[cfg(not(windows))]
fn main() {
    eprintln!("Desktop Pets runs on Windows. The tests run anywhere: cargo test");
}
