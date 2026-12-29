//! Everything that talks to Windows lives under here.

mod app;
mod around;
mod audio;
mod clock;
mod dib;
mod letters;
mod listen;
mod outdoors;
mod sfx;
mod store;
mod theme;
mod tray;
mod trayicon;
mod update;
mod util;
mod window;

use std::ptr::null;

use windows_sys::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS};
use windows_sys::Win32::System::DataExchange::COPYDATASTRUCT;
use windows_sys::Win32::System::Threading::CreateMutexW;
use windows_sys::Win32::UI::WindowsAndMessaging::{FindWindowW, SendMessageTimeoutW, SMTO_ABORTIFHUNG, WM_COPYDATA};

use crate::activity::{self, json_field, Tool};
use crate::hooks;
use util::wide;

/// Starts the app, unless it's already running, in which case the running
/// copy is asked to show its Settings window instead.
pub fn run() {
    let name = wide("Local\\DesktopPets.Instance");
    // the handle is kept open for as long as we run
    let mutex = unsafe { CreateMutexW(null(), 0, name.as_ptr()) };
    if mutex.is_null() || unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
        send(app::COPY_OPEN, b"");
        return;
    }
    crate::note_panics(util::data_dir());
    app::run();
}

/// `desktop-pets hook <tool> <event>`: called by a coding tool's hook. Reads
/// the event JSON from stdin, answers the tool if it expects an answer, and
/// tells the running app what the tool is up to. Always exits quietly.
pub fn hook(tool: &str, event: &str) {
    let Some(tool) = Tool::from_key(tool) else { return };
    let payload = util::read_piped_stdin(256 * 1024, std::time::Duration::from_millis(1500));
    if let Some(reply) = hooks::hook_reply(tool, event) {
        util::print(reply);
    }
    let Some(state) = activity::event_state(tool, event, &payload) else { return };
    let session = json_field(&payload, "session_id").or_else(|| json_field(&payload, "conversationId")).unwrap_or("default");
    let msg = format!("{}\t{}\t{}", tool.key(), app::state_key(state), session);
    send(app::COPY_HOOK, msg.as_bytes());
}

/// `desktop-pets hooks`: prints the snippets to paste into each tool's config.
pub fn print_hooks() {
    let exe = util::command_path();
    let short = util::short_path(&exe);
    let text: String =
        Tool::ALL.iter().map(|&t| format!("{}: {}\n\n{}\n\n", t.label(), hooks::setup_hint(t), hooks::setup(t, &exe, &short))).collect();
    util::print(&text);
}

pub fn print(text: &str) {
    util::print(text);
}

fn send(tag: usize, data: &[u8]) {
    unsafe {
        let class = wide(app::HOST_CLASS);
        let host = FindWindowW(class.as_ptr(), null());
        if host.is_null() {
            return;
        }
        let cds = COPYDATASTRUCT { dwData: tag, cbData: data.len() as u32, lpData: data.as_ptr() as *mut _ };
        let mut result = 0usize;
        SendMessageTimeoutW(host, WM_COPYDATA, 0, &cds as *const _ as isize, SMTO_ABORTIFHUNG, 2000, &mut result);
    }
}
