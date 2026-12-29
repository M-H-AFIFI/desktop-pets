//! Looks at the PC every couple of seconds for the things in `around.rs`:
//! the battery, drives, the Recycle Bin, the internet and the volume. It
//! does that on a thread of its own, because a very full bin takes Windows
//! a moment to add up.

use std::path::PathBuf;
use std::ptr::{null, null_mut};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::time::Duration;

use windows_sys::core::GUID;
use windows_sys::Win32::Networking::WinInet::InternetGetConnectedState;
use windows_sys::Win32::Storage::FileSystem::{GetDriveTypeW, GetLogicalDrives};
use windows_sys::Win32::System::Com::{CoInitializeEx, CoTaskMemFree, CoUninitialize, COINIT_MULTITHREADED};
use windows_sys::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
use windows_sys::Win32::UI::Shell::{FOLDERID_Downloads, SHGetKnownFolderPath, SHQueryRecycleBinW, SHQUERYRBINFO};

use super::audio::{activate, speakers, Com};
use crate::around::{count_finished, Lookout, News, Reading};
use crate::config::Behavior;

const EVERY: Duration = Duration::from_secs(2);
/// The bin is only added up every this many looks.
const BIN_EVERY: u32 = 20;

const IID_VOLUME: GUID = GUID::from_u128(0x5CDF2C82_841E_4546_9722_0CF74078229A);
const GET_LEVEL: usize = 9; // IAudioEndpointVolume::GetMasterVolumeLevelScalar
const GET_MUTE: usize = 15; // IAudioEndpointVolume::GetMute

const DRIVE_NOWHERE: u32 = 1; // DRIVE_NO_ROOT_DIR
const DRIVE_NETWORK: u32 = 4; // DRIVE_REMOTE
const DRIVE_DISC: u32 = 5; // DRIVE_CDROM

/// Which of them to look at. Anything switched off isn't looked at at all.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub struct Wants {
    pub battery: bool,
    pub drives: bool,
    pub bin: bool,
    pub online: bool,
    pub volume: bool,
    pub downloads: bool,
}

impl Wants {
    pub fn of(cfg: &crate::config::Config) -> Wants {
        Wants {
            battery: cfg.does(Behavior::Battery),
            drives: cfg.does(Behavior::Plugged),
            bin: cfg.does(Behavior::Bin),
            online: cfg.does(Behavior::Online),
            volume: cfg.does(Behavior::Volume),
            downloads: cfg.does(Behavior::Downloads),
        }
    }
}

struct Running {
    wants: Wants,
    /// Dropping it stops the thread.
    _stop: Sender<()>,
    news: Receiver<News>,
}

#[derive(Default)]
pub struct Watch(Option<Running>);

impl Watch {
    /// Starts, stops or changes what's being watched to match the settings.
    pub fn follow(&mut self, wants: Wants) {
        if self.0.as_ref().map(|r| r.wants).unwrap_or_default() == wants {
            return;
        }
        self.0 = None;
        if wants == Wants::default() {
            return;
        }
        let (stop, stopped) = channel();
        let (tell, news) = channel();
        let started = std::thread::Builder::new().name("around".into()).stack_size(256 * 1024).spawn(move || watch(wants, stopped, tell));
        if started.is_ok() {
            self.0 = Some(Running { wants, _stop: stop, news });
        }
    }

    pub fn news(&self) -> Option<News> {
        self.0.as_ref()?.news.try_recv().ok()
    }
}

fn watch(wants: Wants, stopped: Receiver<()>, tell: Sender<News>) {
    let com = unsafe { CoInitializeEx(null(), COINIT_MULTITHREADED as u32) } >= 0;
    {
        let downloads = if wants.downloads { downloads_folder() } else { None };
        let mut lookout = Lookout::default();
        let mut bin = None;
        let mut volume: Option<Com> = None;
        for look in 0u32.. {
            if wants.bin && look % BIN_EVERY == 0 {
                bin = bin_size();
            }
            // the default speakers can change, so ask for them again now and then
            if wants.volume && (volume.is_none() || look % 8 == 0) {
                volume = unsafe { speakers().and_then(|s| activate(&s, &IID_VOLUME)) };
            }
            let mut now = Reading { bin, ..Reading::default() };
            if wants.battery {
                (now.plugged, now.battery) = battery();
            }
            if wants.drives {
                now.drives = Some(drives());
            }
            if wants.online {
                now.online = Some(online());
            }
            if let Some(v) = &volume {
                (now.volume, now.muted) = unsafe { level(v) };
            }
            now.downloads = downloads.as_deref().and_then(count_finished);
            for news in lookout.look(now) {
                if tell.send(news).is_err() {
                    break;
                }
            }
            if !matches!(stopped.recv_timeout(EVERY), Err(RecvTimeoutError::Timeout)) {
                break;
            }
        }
    }
    if com {
        unsafe { CoUninitialize() };
    }
}

/// Whether it's plugged in, and how full the battery is. A desktop PC has
/// no battery and stays quiet.
fn battery() -> (Option<bool>, Option<u8>) {
    const NO_BATTERY: u8 = 128;
    const UNKNOWN: u8 = 255;
    let mut s: SYSTEM_POWER_STATUS = unsafe { std::mem::zeroed() };
    if unsafe { GetSystemPowerStatus(&mut s) } == 0 || s.BatteryFlag == UNKNOWN || s.BatteryFlag & NO_BATTERY != 0 {
        return (None, None);
    }
    let plugged = match s.ACLineStatus {
        0 => Some(false),
        1 => Some(true),
        _ => None,
    };
    (plugged, (s.BatteryLifePercent <= 100).then_some(s.BatteryLifePercent))
}

/// How many drives there are, leaving out discs and network drives.
fn drives() -> u32 {
    let mask = unsafe { GetLogicalDrives() };
    let real = |i: &u32| {
        let root = [b'A' as u16 + *i as u16, b':' as u16, b'\\' as u16, 0];
        mask & (1 << i) != 0 && !matches!(unsafe { GetDriveTypeW(root.as_ptr()) }, 0 | DRIVE_NOWHERE | DRIVE_NETWORK | DRIVE_DISC)
    };
    (0..26u32).filter(real).count() as u32
}

/// Megabytes in the Recycle Bin, over all drives.
fn bin_size() -> Option<u64> {
    let mut info: SHQUERYRBINFO = unsafe { std::mem::zeroed() };
    info.cbSize = std::mem::size_of::<SHQUERYRBINFO>() as u32;
    let ok = unsafe { SHQueryRecycleBinW(null(), &mut info) } >= 0;
    let (size, items) = (info.i64Size.max(0) as u64, info.i64NumItems);
    // a few tiny files still count as something
    ok.then_some(if items > 0 { (size >> 20).max(1) } else { 0 })
}

/// Windows already knows; nothing is sent anywhere to find out.
fn online() -> bool {
    let mut how = 0u32;
    unsafe { InternetGetConnectedState(&mut how, 0) != 0 }
}

unsafe fn level(volume: &Com) -> (Option<f32>, Option<bool>) {
    type LevelFn = unsafe extern "system" fn(*mut std::ffi::c_void, *mut f32) -> i32;
    type MuteFn = unsafe extern "system" fn(*mut std::ffi::c_void, *mut i32) -> i32;
    let (mut v, mut m) = (0.0f32, 0i32);
    let get_level: LevelFn = std::mem::transmute(volume.method(GET_LEVEL));
    let get_mute: MuteFn = std::mem::transmute(volume.method(GET_MUTE));
    let v = (get_level(volume.ptr(), &mut v) >= 0).then_some(v);
    let m = (get_mute(volume.ptr(), &mut m) >= 0).then_some(m != 0);
    (v, m)
}

fn downloads_folder() -> Option<PathBuf> {
    let mut path = null_mut();
    unsafe {
        let ok = SHGetKnownFolderPath(&FOLDERID_Downloads, 0, null_mut(), &mut path) >= 0;
        let found = (ok && !path.is_null()).then(|| PathBuf::from(super::util::from_wide_ptr(path)));
        CoTaskMemFree(path as *const _);
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// None of these may fail or hang on a PC without the thing in question.
    #[test]
    fn looking_around_works_on_any_pc() {
        let (_, level) = battery();
        assert!(level.unwrap_or(0) <= 100);
        assert!(drives() >= 1, "there's always the one Windows is on");
        bin_size();
        online();
        assert!(downloads_folder().is_some());
    }

    #[test]
    fn it_starts_and_stops_with_the_settings() {
        let mut w = Watch::default();
        w.follow(Wants::default());
        assert!(w.0.is_none());
        w.follow(Wants { battery: true, ..Wants::default() });
        assert!(w.0.is_some());
        assert_eq!(w.news(), None);
        w.follow(Wants::default());
        assert!(w.0.is_none());
    }
}
