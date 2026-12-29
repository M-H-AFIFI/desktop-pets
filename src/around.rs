//! What happens on the PC that a pet might notice: the battery, a USB stick,
//! a finished download, the bin, the internet and the volume. Only that it
//! happened. Not which file, not which drive, and nothing is written down.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum News {
    /// The charger went in.
    Charging,
    /// The charger came out.
    OnBattery,
    BatteryLow,
    BatteryFull,
    UsbIn,
    UsbOut,
    Download,
    BinFull,
    BinEmptied,
    Offline,
    Online,
    /// Turned right up.
    Loud,
    Muted,
}

impl News {
    pub const ALL: [News; 13] = [
        News::Charging,
        News::OnBattery,
        News::BatteryLow,
        News::BatteryFull,
        News::UsbIn,
        News::UsbOut,
        News::Download,
        News::BinFull,
        News::BinEmptied,
        News::Offline,
        News::Online,
        News::Loud,
        News::Muted,
    ];

    pub fn key(self) -> &'static str {
        match self {
            News::Charging => "charging",
            News::OnBattery => "on_battery",
            News::BatteryLow => "battery_low",
            News::BatteryFull => "battery_full",
            News::UsbIn => "usb_in",
            News::UsbOut => "usb_out",
            News::Download => "download",
            News::BinFull => "bin_full",
            News::BinEmptied => "bin_emptied",
            News::Offline => "offline",
            News::Online => "online",
            News::Loud => "loud",
            News::Muted => "muted",
        }
    }

    /// The switch that turns it off.
    pub fn behavior(self) -> crate::config::Behavior {
        use crate::config::Behavior;
        match self {
            News::Charging | News::OnBattery | News::BatteryLow | News::BatteryFull => Behavior::Battery,
            News::UsbIn | News::UsbOut => Behavior::Plugged,
            News::Download => Behavior::Downloads,
            News::BinFull | News::BinEmptied => Behavior::Bin,
            News::Offline | News::Online => Behavior::Online,
            News::Loud | News::Muted => Behavior::Volume,
        }
    }
}

/// One look at the PC. What the system couldn't say stays `None`.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Reading {
    /// Plugged into the wall.
    pub plugged: Option<bool>,
    /// 0 to 100.
    pub battery: Option<u8>,
    /// USB sticks and other drives that come and go.
    pub drives: Option<u32>,
    /// How much is in the bin, in megabytes.
    pub bin: Option<u64>,
    pub online: Option<bool>,
    /// 0 to 1, and nothing while it's muted.
    pub volume: Option<f32>,
    pub muted: Option<bool>,
    /// Finished files in the Downloads folder.
    pub downloads: Option<u32>,
}

/// Below this the battery is low, and it has to climb a bit before it can
/// be low again.
const LOW: u8 = 20;
/// More than this in the bin, in megabytes, and it's time to empty it.
const FULL_BIN: u64 = 2048;
const LOUD: f32 = 0.8;

/// Compares each look with the last and says what's new.
#[derive(Default)]
pub struct Lookout {
    last: Option<Reading>,
    low: bool,
    full: bool,
    bin: bool,
    loud: bool,
    /// How many looks in a row the internet has been gone. Wifi hiccups.
    gone: u8,
    offline: bool,
}

impl Lookout {
    /// The first look only sets the scene: nobody wants to hear at startup
    /// about everything that's already so.
    pub fn look(&mut self, now: Reading) -> Vec<News> {
        let mut out = Vec::new();
        let first = self.last.is_none();
        let last = self.last.replace(now).unwrap_or(now);

        if let (Some(a), Some(b)) = (last.plugged, now.plugged) {
            if a != b {
                out.push(if b { News::Charging } else { News::OnBattery });
            }
        }
        if let (Some(level), Some(plugged)) = (now.battery, now.plugged) {
            let low = !plugged && level <= if self.low { LOW + 5 } else { LOW };
            if low && !self.low && !first {
                out.push(News::BatteryLow);
            }
            self.low = low;
            let full = plugged && level >= if self.full { 95 } else { 100 };
            if full && !self.full && !first {
                out.push(News::BatteryFull);
            }
            self.full = full;
        }
        if let (Some(a), Some(b)) = (last.drives, now.drives) {
            if b > a {
                out.push(News::UsbIn);
            } else if b < a {
                out.push(News::UsbOut);
            }
        }
        if let Some(size) = now.bin {
            let full = size >= if self.bin { FULL_BIN / 2 } else { FULL_BIN };
            if full && !self.bin && !first {
                out.push(News::BinFull);
            }
            if size == 0 && last.bin.is_some_and(|b| b > 0) {
                out.push(News::BinEmptied);
            }
            self.bin = full;
        }
        if let Some(online) = now.online {
            self.gone = if online { 0 } else { self.gone.saturating_add(1) };
            if first {
                self.offline = !online;
            } else if self.offline && online {
                self.offline = false;
                out.push(News::Online);
            } else if !self.offline && self.gone >= 2 {
                self.offline = true;
                out.push(News::Offline);
            }
        }
        if let (Some(a), Some(b)) = (last.muted, now.muted) {
            if b && !a {
                out.push(News::Muted);
            }
        }
        if let Some(v) = now.volume {
            let loud = v >= if self.loud { LOUD - 0.15 } else { LOUD };
            if loud && !self.loud && !first {
                out.push(News::Loud);
            }
            self.loud = loud;
        }
        if let (Some(a), Some(b)) = (last.downloads, now.downloads) {
            if b > a {
                out.push(News::Download);
            }
        }
        out
    }
}

/// How many finished files are in a folder. Only the names are looked at,
/// to leave out the ones a browser is still busy with.
pub fn count_finished(folder: &std::path::Path) -> Option<u32> {
    let half = |name: &str| {
        let name = name.to_ascii_lowercase();
        name.starts_with('.') || [".crdownload", ".part", ".partial", ".download", ".opdownload", ".tmp"].iter().any(|e| name.ends_with(e))
    };
    let names = std::fs::read_dir(folder).ok()?.flatten().map(|f| f.file_name());
    Some(names.filter(|n| !half(&n.to_string_lossy())).count() as u32)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quiet() -> Reading {
        Reading {
            plugged: Some(false),
            battery: Some(60),
            drives: Some(0),
            bin: Some(10),
            online: Some(true),
            volume: Some(0.4),
            muted: Some(false),
            downloads: Some(3),
        }
    }

    #[test]
    fn starting_up_is_not_news() {
        let mut l = Lookout::default();
        let busy = Reading { battery: Some(5), bin: Some(9000), online: Some(false), volume: Some(1.0), ..quiet() };
        assert!(l.look(busy).is_empty());
        assert!(l.look(busy).is_empty());
        assert_eq!(l.look(Reading { online: Some(true), ..busy }), vec![News::Online]);
    }

    #[test]
    fn a_flat_battery_is_mentioned_once() {
        let mut l = Lookout::default();
        l.look(quiet());
        assert!(l.look(Reading { battery: Some(21), ..quiet() }).is_empty());
        assert_eq!(l.look(Reading { battery: Some(20), ..quiet() }), vec![News::BatteryLow]);
        for level in [21, 20, 19, 22] {
            assert!(l.look(Reading { battery: Some(level), ..quiet() }).is_empty(), "{level}");
        }
        assert_eq!(l.look(Reading { battery: Some(22), plugged: Some(true), ..quiet() }), vec![News::Charging]);
        assert_eq!(l.look(Reading { battery: Some(100), plugged: Some(true), ..quiet() }), vec![News::BatteryFull]);
        assert!(l.look(Reading { battery: Some(99), plugged: Some(true), ..quiet() }).is_empty());
        assert!(l.look(Reading { battery: Some(100), plugged: Some(true), ..quiet() }).is_empty());
    }

    #[test]
    fn a_wifi_hiccup_is_nothing() {
        let mut l = Lookout::default();
        l.look(quiet());
        let gone = Reading { online: Some(false), ..quiet() };
        assert!(l.look(gone).is_empty());
        assert!(l.look(quiet()).is_empty());
        assert!(l.look(gone).is_empty());
        assert_eq!(l.look(gone), vec![News::Offline]);
        assert!(l.look(gone).is_empty());
        assert_eq!(l.look(quiet()), vec![News::Online]);
    }

    #[test]
    fn drives_downloads_the_bin_and_the_volume() {
        let mut l = Lookout::default();
        l.look(quiet());
        assert_eq!(l.look(Reading { drives: Some(1), ..quiet() }), vec![News::UsbIn]);
        assert_eq!(l.look(quiet()), vec![News::UsbOut]);
        assert_eq!(l.look(Reading { downloads: Some(4), ..quiet() }), vec![News::Download]);
        assert!(l.look(quiet()).is_empty(), "deleting a file is not a download");
        assert_eq!(l.look(Reading { bin: Some(3000), ..quiet() }), vec![News::BinFull]);
        assert_eq!(l.look(Reading { bin: Some(0), ..quiet() }), vec![News::BinEmptied]);
        l.look(quiet());
        assert_eq!(l.look(Reading { volume: Some(0.9), ..quiet() }), vec![News::Loud]);
        assert!(l.look(Reading { volume: Some(0.7), ..quiet() }).is_empty());
        assert!(l.look(Reading { volume: Some(0.85), ..quiet() }).is_empty());
        assert_eq!(l.look(Reading { muted: Some(true), ..quiet() }), vec![News::Muted]);
    }

    #[test]
    fn half_a_download_is_not_a_download() {
        let dir = std::env::temp_dir().join(format!("pets-downloads-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        for name in ["cat.jpg", "film.mkv.crdownload", "song.mp3.part", "Unconfirmed 1234.CRDOWNLOAD", ".hidden", "notes.TMP"] {
            std::fs::write(dir.join(name), "").unwrap();
        }
        assert_eq!(count_finished(&dir), Some(1));
        std::fs::rename(dir.join("song.mp3.part"), dir.join("song.mp3")).unwrap();
        assert_eq!(count_finished(&dir), Some(2));
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(count_finished(&dir), None);
    }

    #[test]
    fn a_pc_that_says_nothing_has_no_news() {
        let mut l = Lookout::default();
        for _ in 0..5 {
            assert!(l.look(Reading::default()).is_empty());
        }
    }

    #[test]
    fn keys_are_all_different() {
        let mut keys: Vec<_> = News::ALL.iter().map(|n| n.key()).collect();
        keys.sort();
        keys.dedup();
        assert_eq!(keys.len(), News::ALL.len());
    }
}
