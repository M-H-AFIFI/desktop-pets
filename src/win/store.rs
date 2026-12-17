//! What changes when the app runs from its Microsoft Store package (MSIX).
//!
//! The Store keeps the app up to date itself, the package folder can't be
//! written to, and its registry writes are kept private to the package, so a
//! value under `Run` would never be seen by Windows. Starting with Windows
//! goes through the package's startup task instead.

use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::OnceLock;

use windows::core::HSTRING;
use windows::ApplicationModel::{StartupTask, StartupTaskState};
use windows_sys::Win32::Foundation::{APPMODEL_ERROR_NO_PACKAGE, ERROR_INSUFFICIENT_BUFFER};
use windows_sys::Win32::Storage::Packaging::Appx::GetCurrentPackageFullName;

/// Must match the `TaskId` of the startup task in `AppxManifest.xml`.
const TASK_ID: &str = "TaskbarCompanionsStartup";

/// The command name the package registers, so hook commands keep working
/// after the Store updates the app to a folder with a new version in it.
pub const ALIAS: &str = "desktop-pets.exe";

/// True when running from the MSIX package.
pub fn packaged() -> bool {
    static PACKAGED: OnceLock<bool> = OnceLock::new();
    *PACKAGED.get_or_init(|| {
        let mut len = 0u32;
        let err = unsafe { GetCurrentPackageFullName(&mut len, std::ptr::null_mut()) };
        err != APPMODEL_ERROR_NO_PACKAGE && (err == ERROR_INSUFFICIENT_BUFFER || err == 0)
    })
}

// 0 = not read yet, then one of these
const OFF: u8 = 1;
const ON: u8 = 2;
// turned off in Task Manager or Settings, which only the user can undo
const BLOCKED: u8 = 3;

static STATE: AtomicU8 = AtomicU8::new(0);

fn task() -> Option<StartupTask> {
    StartupTask::GetAsync(&HSTRING::from(TASK_ID)).ok()?.get().ok()
}

fn read(task: &StartupTask) -> u8 {
    match task.State() {
        Ok(StartupTaskState::Enabled | StartupTaskState::EnabledByPolicy) => ON,
        Ok(StartupTaskState::DisabledByUser | StartupTaskState::DisabledByPolicy) => BLOCKED,
        _ => OFF,
    }
}

/// Reads the startup task again. Blocks for a moment, so it runs off the
/// UI thread; `starts_with_windows` answers from the last read.
pub fn refresh() {
    let state = std::thread::spawn(|| task().map(|t| read(&t)).unwrap_or(OFF)).join().unwrap_or(OFF);
    STATE.store(state, Ordering::Relaxed);
}

pub fn starts_with_windows() -> bool {
    if STATE.load(Ordering::Relaxed) == 0 {
        refresh();
    }
    STATE.load(Ordering::Relaxed) == ON
}

/// Turns the startup task on or off. Windows won't let an app turn it back
/// on after the user turned it off in Task Manager, so then this opens the
/// Startup apps page in Settings where they can.
pub fn set_starts_with_windows(on: bool) {
    let blocked = std::thread::spawn(move || {
        let Some(task) = task() else { return false };
        if read(&task) == BLOCKED {
            return true;
        }
        if on {
            let _ = task.RequestEnableAsync().and_then(|op| op.get());
        } else {
            let _ = task.Disable();
        }
        false
    })
    .join()
    .unwrap_or(false);
    if blocked {
        super::util::open_settings("ms-settings:startupapps");
    }
    refresh();
}
