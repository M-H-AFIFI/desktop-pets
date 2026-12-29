//! Looks at the computer for the things in the other `around.rs`. On Linux
//! they're all files the system keeps up to date anyway. On a Mac, only the
//! drives can be seen without asking you for permission.

use crate::around::Reading;
use crate::config::{Behavior, Config};

/// Whether pets can notice this on the system we're on.
pub fn can_notice(b: Behavior) -> bool {
    match b {
        // nothing here can hear the music or see the volume
        Behavior::Dance | Behavior::Volume => false,
        Behavior::Battery | Behavior::Downloads | Behavior::Bin | Behavior::Online => cfg!(target_os = "linux"),
        _ => true,
    }
}

#[cfg(target_os = "linux")]
pub fn look(cfg: &Config) -> Reading {
    use std::path::{Path, PathBuf};
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let mut now = Reading::default();
    if cfg.does(Behavior::Battery) {
        (now.plugged, now.battery) = battery(Path::new("/sys/class/power_supply"));
    }
    if cfg.does(Behavior::Plugged) {
        now.drives = std::fs::read_to_string("/proc/mounts").ok().map(|m| drives(&m));
    }
    if cfg.does(Behavior::Online) {
        now.online = online(Path::new("/sys/class/net"));
    }
    if cfg.does(Behavior::Bin) {
        let data = std::env::var_os("XDG_DATA_HOME").map(PathBuf::from).or_else(|| Some(home.as_ref()?.join(".local/share")));
        now.bin = data.and_then(|d| bin_size(&d.join("Trash")));
    }
    if cfg.does(Behavior::Downloads) {
        now.downloads = home.and_then(|h| crate::around::count_finished(&h.join("Downloads")));
    }
    now
}

#[cfg(target_os = "macos")]
pub fn look(cfg: &Config) -> Reading {
    let drives = || Some(std::fs::read_dir("/Volumes").ok()?.count() as u32);
    Reading { drives: if cfg.does(Behavior::Plugged) { drives() } else { None }, ..Reading::default() }
}

#[cfg(target_os = "linux")]
fn word(path: std::path::PathBuf) -> Option<String> {
    std::fs::read_to_string(path).ok().map(|s| s.trim().to_string())
}

#[cfg(target_os = "linux")]
fn battery(supplies: &std::path::Path) -> (Option<bool>, Option<u8>) {
    let Ok(dir) = std::fs::read_dir(supplies) else { return (None, None) };
    for d in dir.flatten().map(|d| d.path()) {
        // a wireless mouse has a battery too, but it isn't this one
        let mouse = word(d.join("scope")).is_some_and(|s| s == "Device");
        if mouse || word(d.join("type")).as_deref() != Some("Battery") {
            continue;
        }
        let plugged = word(d.join("status")).and_then(|s| match s.as_str() {
            "Discharging" => Some(false),
            "Charging" | "Full" | "Not charging" => Some(true),
            _ => None,
        });
        return (plugged, word(d.join("capacity")).and_then(|c| c.parse().ok()));
    }
    (None, None)
}

/// Drives your desktop mounts for you when you plug them in.
#[cfg(target_os = "linux")]
fn drives(mounts: &str) -> u32 {
    let at = |line: &str| line.split_whitespace().nth(1).map(str::to_string);
    mounts.lines().filter_map(at).filter(|p| p.starts_with("/media/") || p.starts_with("/run/media/")).count() as u32
}

#[cfg(target_os = "linux")]
fn online(net: &std::path::Path) -> Option<bool> {
    let up = |d: std::path::PathBuf| {
        let real = d.join("device").exists();
        real.then(|| word(d.join("operstate")).as_deref() == Some("up"))
    };
    let cards: Vec<bool> = std::fs::read_dir(net).ok()?.flatten().filter_map(|d| up(d.path())).collect();
    (!cards.is_empty()).then(|| cards.contains(&true))
}

/// Megabytes in the trash. File managers keep a list of how big the folders
/// in it are, so there's no need to go through them.
#[cfg(target_os = "linux")]
fn bin_size(trash: &std::path::Path) -> Option<u64> {
    let mut bytes = 0u64;
    let mut items = 0;
    for f in std::fs::read_dir(trash.join("files")).ok()?.flatten() {
        items += 1;
        bytes += f.metadata().ok().filter(|m| m.is_file()).map_or(0, |m| m.len());
    }
    let folders = std::fs::read_to_string(trash.join("directorysizes")).unwrap_or_default();
    bytes += folders.lines().filter_map(|l| l.split(' ').next()?.parse::<u64>().ok()).sum::<u64>();
    Some(if items > 0 { (bytes >> 20).max(1) } else { 0 })
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;
    use std::fs;

    fn folder(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("pets-around-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn finds_the_laptop_battery_and_not_the_mouse() {
        let d = folder("power");
        for (name, files) in [
            ("hidpp_battery_0", [("type", "Battery"), ("scope", "Device"), ("status", "Discharging"), ("capacity", "5")]),
            ("BAT0", [("type", "Battery"), ("scope", "System"), ("status", "Charging"), ("capacity", "81")]),
        ] {
            fs::create_dir_all(d.join(name)).unwrap();
            for (f, v) in files {
                fs::write(d.join(name).join(f), format!("{v}\n")).unwrap();
            }
        }
        assert_eq!(battery(&d), (Some(true), Some(81)));
        fs::remove_dir_all(&d).unwrap();
        assert_eq!(battery(&d), (None, None));
    }

    #[test]
    fn counts_sticks_and_adds_up_the_trash() {
        let mounts = "/dev/sda2 / ext4 rw 0 0\n/dev/sdb1 /run/media/me/STICK vfat rw 0 0\n/dev/sdc1 /media/me/CAMERA exfat rw 0 0\n";
        assert_eq!(drives(mounts), 2);
        let d = folder("trash");
        assert_eq!(bin_size(&d), None);
        fs::create_dir_all(d.join("files/holiday")).unwrap();
        fs::write(d.join("directorysizes"), "3221225472 1700000000 holiday\n").unwrap();
        assert_eq!(bin_size(&d), Some(3072));
        fs::remove_dir_all(d.join("files/holiday")).unwrap();
        fs::remove_file(d.join("directorysizes")).unwrap();
        assert_eq!(bin_size(&d), Some(0));
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn offline_is_when_no_card_is_up() {
        let d = folder("net");
        for (card, real, state) in [("lo", false, "unknown"), ("wlan0", true, "down"), ("eth0", true, "up")] {
            fs::create_dir_all(d.join(card)).unwrap();
            if real {
                fs::create_dir_all(d.join(card).join("device")).unwrap();
            }
            fs::write(d.join(card).join("operstate"), state).unwrap();
        }
        assert_eq!(online(&d), Some(true));
        fs::write(d.join("eth0/operstate"), "down").unwrap();
        assert_eq!(online(&d), Some(false));
        fs::remove_dir_all(&d).unwrap();
        assert_eq!(online(&d), None);
    }
}
