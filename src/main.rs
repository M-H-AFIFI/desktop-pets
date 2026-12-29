// No console window when started normally.
#![cfg_attr(windows, windows_subsystem = "windows")]
// Linux and macOS use the core modules too, but not every part of them
// (the music meter and the in-app installer are Windows only).
#![cfg_attr(not(windows), allow(dead_code))]
// Drawing helpers take a position, a size and a colour; bundling them into
// structs just to please the lint would make the call sites worse.
#![allow(clippy::too_many_arguments)]

mod activity;
mod air;
mod around;
mod config;
#[cfg(any(target_os = "linux", target_os = "macos"))]
mod desk;
mod draw;
mod hooks;
mod icon;
mod looks;
mod music;
mod pace;
mod pet;
mod raster;
mod rng;
mod scene;
mod season;
mod sha256;
mod sound;
mod sprite;
mod stats;
#[cfg(any(windows, test))]
mod ui;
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

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        ["hook", tool, event, ..] => desk::hook(tool, event),
        ["hooks"] => desk::print_hooks(),
        ["--version" | "-V"] => println!("desktop-pets {}", env!("CARGO_PKG_VERSION")),
        _ => desk::run(),
    }
}

/// Release builds abort on a panic without a word, so the message is kept in
/// `crash.txt` next to the settings, where a bug report can pick it up.
#[cfg(any(windows, target_os = "linux", target_os = "macos"))]
fn note_panics(dir: std::path::PathBuf) {
    let default = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let text = format!("desktop-pets {} stopped: {info}\n", env!("CARGO_PKG_VERSION"));
        let _ = std::fs::write(dir.join("crash.txt"), text);
        default(info);
    }));
}

#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
fn main() {
    eprintln!("Taskbar Companions runs on Windows, Linux and macOS.");
}
