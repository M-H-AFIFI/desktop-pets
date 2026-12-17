//! Settings live in a small text file so they're easy to read and change by
//! hand: `%APPDATA%\desktop-pets\config.ini`. The Settings window writes the
//! same file. Unknown keys and bad values are ignored rather than fatal.

use std::collections::BTreeMap;

use crate::activity::Tool;

/// Which screen the pets live on, for people with more than one.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Screen {
    /// The one with the taskbar or the menu bar.
    Main,
    /// Counted from the left, starting at 0.
    Number(usize),
    /// Each pet gets the next screen along, so they spread out.
    Every,
}

impl Screen {
    fn key(self) -> String {
        match self {
            Screen::Main => "main".into(),
            Screen::Number(n) => (n + 1).to_string(),
            Screen::Every => "all".into(),
        }
    }

    fn from_key(v: &str) -> Option<Screen> {
        match v.trim().to_ascii_lowercase().as_str() {
            "main" | "primary" => Some(Screen::Main),
            "all" | "every" | "spread" => Some(Screen::Every),
            n => n.parse::<usize>().ok().filter(|&n| n >= 1).map(|n| Screen::Number(n - 1)),
        }
    }

    /// A point on the screen that the `nth` pet should live on, or `None`
    /// when there's nothing to choose from.
    pub fn home(self, displays: &[Display], nth: usize) -> Option<(i32, i32)> {
        let mut sorted: Vec<&Display> = displays.iter().collect();
        sorted.sort_by_key(|d| (d.x, d.y));
        let main = sorted.iter().position(|d| d.main).unwrap_or(0);
        let pick = match self {
            Screen::Main => main,
            Screen::Number(n) if n < sorted.len() => n,
            Screen::Number(_) => main,
            // start on the main screen and go round from there
            Screen::Every => (main + nth) % sorted.len().max(1),
        };
        sorted.get(pick).map(|d| (d.x + d.w / 2, d.y + d.h / 2))
    }
}

/// A screen as the system reports it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Display {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub main: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Theme {
    System,
    Light,
    Dark,
}

impl Theme {
    fn key(self) -> &'static str {
        match self {
            Theme::System => "system",
            Theme::Light => "light",
            Theme::Dark => "dark",
        }
    }
}

/// Things the pets can do on their own, each of which can be turned off in
/// Settings.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Behavior {
    Dance,
    Apps,
    Play,
    PlayAlone,
    PlayTogether,
    Peek,
    Taskbar,
    Greet,
    Cheer,
    WelcomeBack,
    Wander,
    Climb,
    NightNaps,
    Chime,
}

impl Behavior {
    /// In the order the settings show them, two to a row.
    pub const ALL: [Behavior; 14] = [
        Behavior::Dance,
        Behavior::Apps,
        Behavior::Play,
        Behavior::PlayAlone,
        Behavior::PlayTogether,
        Behavior::Peek,
        Behavior::Taskbar,
        Behavior::Greet,
        Behavior::Cheer,
        Behavior::WelcomeBack,
        Behavior::Wander,
        Behavior::NightNaps,
        Behavior::Chime,
        Behavior::Climb,
    ];

    /// Ringing the hour starts off, everything else starts on.
    /// Ringing the hour and joining in with other apps start switched off;
    /// the app only looks at other windows once someone turns that on.
    pub fn default_on(self) -> bool {
        !matches!(self, Behavior::Chime | Behavior::Apps)
    }

    pub fn index(self) -> usize {
        Behavior::ALL.iter().position(|a| *a == self).unwrap_or(0)
    }

    pub fn key(self) -> &'static str {
        match self {
            Behavior::Dance => "dance_to_music",
            Behavior::Apps => "join_in_with_apps",
            Behavior::Play => "play_with_cursor",
            Behavior::WelcomeBack => "welcome_back",
            Behavior::Cheer => "cheer_you_on",
            Behavior::Greet => "greet_each_other",
            Behavior::Wander => "wander",
            Behavior::NightNaps => "sleepy_at_night",
            Behavior::PlayAlone => "play_on_their_own",
            Behavior::PlayTogether => "play_tag",
            Behavior::Peek => "hide_in_taskbar",
            Behavior::Taskbar => "notice_taskbar",
            Behavior::Chime => "ring_the_hour",
            Behavior::Climb => "climb_on_windows",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Behavior::Dance => "Dance to music and videos",
            Behavior::Apps => "Join in with your apps",
            Behavior::Play => "Play with the cursor",
            Behavior::WelcomeBack => "Nap while you're away",
            Behavior::Cheer => "Cheer you on",
            Behavior::Greet => "Say hi to each other",
            Behavior::Wander => "Wander around",
            Behavior::NightNaps => "Get sleepy at night",
            Behavior::PlayAlone => "Play on their own",
            Behavior::PlayTogether => "Play tag together",
            Behavior::Peek => "Hide in the taskbar",
            Behavior::Taskbar => "Notice the taskbar",
            Behavior::Chime => "Ring the hour",
            Behavior::Climb => "Climb onto windows",
        }
    }

    pub fn about(self) -> &'static str {
        match self {
            Behavior::Dance => "Hop and groove along whenever your computer is playing sound",
            Behavior::Apps => "Watch videos with you, drum along in music apps, cook along with recipes",
            Behavior::Play => "Wiggle the cursor near a pet and it pounces",
            Behavior::WelcomeBack => "Curl up when you step away, then greet you when you're back",
            Behavior::Cheer => "A little celebration after a long stretch of work",
            Behavior::Greet => "Pets that bump into each other share a heart or a high five",
            Behavior::Wander => "Stroll along the taskbar and follow the cursor around",
            Behavior::NightNaps => "Nap more often late at night",
            Behavior::PlayAlone => "Bounce a ball, fly a kite, blow bubble gum and get the zoomies",
            Behavior::PlayTogether => "Pets that meet sometimes start a game of tag",
            Behavior::Peek => "Duck down behind the taskbar and pop up somewhere else",
            Behavior::Taskbar => "Jump at clicks nearby and look up when an app flashes",
            Behavior::Chime => "Walk over to the clock and ring a little bell on the hour",
            Behavior::Climb => "Jump up and sit on the window you're using, and ride along if you move it",
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct Config {
    /// Pets shown on the taskbar, in order.
    pub pets: Vec<String>,
    /// The pet that works along with each coding tool, in `Tool::ALL` order;
    /// empty means none.
    pub tool_pets: [String; Tool::ALL.len()],
    /// Sprite pixels to screen pixels, before Windows display scaling.
    pub size: u32,
    pub theme: Theme,
    pub hide_in_fullscreen: bool,
    /// Minutes between break reminders, 0 for none.
    pub break_minutes: u32,
    /// Clicks pass through the pets entirely.
    pub ghost: bool,
    pub check_updates: bool,
    /// The pets make little sounds.
    pub sounds: bool,
    /// Index into `VOLUMES`.
    pub sound_volume: usize,
    /// On or off for each of `Behavior::ALL`.
    pub behaviors: [bool; Behavior::ALL.len()],
    pub screen: Screen,
}

/// Who works along with each tool until you choose.
pub fn default_tool_pet(tool: Tool) -> &'static str {
    match tool {
        Tool::Claude => "bolt",
        Tool::Codex => "pip",
        Tool::Antigravity => "ember",
        Tool::OpenCode => "fig",
        Tool::Hermes => "nori",
    }
}

pub const SIZE_MIN: u32 = 2;
pub const SIZE_MAX: u32 = 6;
pub const BREAK_CHOICES: [u32; 4] = [0, 30, 45, 60];
/// How long a focus session from the tray lasts, in minutes.
pub const FOCUS_MINUTES: f64 = 25.0;
/// Pet sound volumes: the name in the settings file and how loud it plays.
pub const VOLUMES: [(&str, f32); 3] = [("quiet", 0.3), ("medium", 0.6), ("loud", 1.0)];

impl Default for Config {
    fn default() -> Config {
        Config {
            pets: vec!["mochi".into(), "bolt".into()],
            tool_pets: Tool::ALL.map(|t| default_tool_pet(t).to_string()),
            size: 3,
            theme: Theme::System,
            hide_in_fullscreen: true,
            break_minutes: 0,
            ghost: false,
            check_updates: true,
            sounds: true,
            sound_volume: 0,
            behaviors: Behavior::ALL.map(Behavior::default_on),
            screen: Screen::Main,
        }
    }
}

fn parse_bool(v: &str) -> Option<bool> {
    match v.to_ascii_lowercase().as_str() {
        "true" | "yes" | "on" | "1" => Some(true),
        "false" | "no" | "off" | "0" => Some(false),
        _ => None,
    }
}

/// Reads `key = value` lines. `#` and `;` start comments.
pub fn parse_ini(text: &str) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for line in text.lines() {
        let line = line.trim().trim_start_matches('\u{feff}');
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') || line.starts_with('[') {
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            out.insert(k.trim().to_ascii_lowercase(), v.trim().to_string());
        }
    }
    out
}

impl Config {
    /// `known` is the list of pet ids that exist, used to drop typos.
    pub fn parse(text: &str, known: &[&str]) -> Config {
        let mut c = Config::default();
        let map = parse_ini(text);
        let pet = |v: &str| -> Option<String> {
            let v = v.trim().to_ascii_lowercase();
            if v.is_empty() || v == "none" {
                Some(String::new())
            } else if known.contains(&v.as_str()) {
                Some(v)
            } else {
                None
            }
        };
        if let Some(v) = map.get("pets") {
            let mut list: Vec<String> = Vec::new();
            for p in v.split(',').filter_map(pet) {
                if !p.is_empty() && !list.contains(&p) {
                    list.push(p);
                }
            }
            c.pets = list;
        }
        for tool in Tool::ALL {
            if let Some(v) = map.get(tool.key()).and_then(|v| pet(v)) {
                c.tool_pets[tool.index()] = v;
            }
        }
        if let Some(v) = map.get("size").and_then(|v| v.parse::<u32>().ok()) {
            c.size = v.clamp(SIZE_MIN, SIZE_MAX);
        }
        if let Some(v) = map.get("theme") {
            c.theme = match v.to_ascii_lowercase().as_str() {
                "light" => Theme::Light,
                "dark" => Theme::Dark,
                _ => Theme::System,
            };
        }
        if let Some(v) = map.get("hide_in_fullscreen").and_then(|v| parse_bool(v)) {
            c.hide_in_fullscreen = v;
        }
        if let Some(v) = map.get("break_reminder").and_then(|v| v.trim_end_matches("min").trim().parse::<u32>().ok()) {
            c.break_minutes = if v == 0 { 0 } else { v.clamp(10, 240) };
        }
        if let Some(v) = map.get("click_through").and_then(|v| parse_bool(v)) {
            c.ghost = v;
        }
        if let Some(v) = map.get("check_for_updates").and_then(|v| parse_bool(v)) {
            c.check_updates = v;
        }
        if let Some(v) = map.get("pet_sounds").and_then(|v| parse_bool(v)) {
            c.sounds = v;
        }
        if let Some(v) = map.get("sound_volume") {
            let v = v.to_ascii_lowercase();
            if let Some(i) = VOLUMES.iter().position(|(name, _)| *name == v) {
                c.sound_volume = i;
            }
        }
        for a in Behavior::ALL {
            if let Some(v) = map.get(a.key()).and_then(|v| parse_bool(v)) {
                c.behaviors[a.index()] = v;
            }
        }
        if let Some(v) = map.get("screen").and_then(|v| Screen::from_key(v)) {
            c.screen = v;
        }
        c
    }

    /// How loud the pets' sounds play, 0 to 1; 0 when they're switched off.
    pub fn volume(&self) -> f32 {
        if self.sounds {
            VOLUMES[self.sound_volume.min(VOLUMES.len() - 1)].1
        } else {
            0.0
        }
    }

    pub fn does(&self, a: Behavior) -> bool {
        self.behaviors[a.index()]
    }

    pub fn set_does(&mut self, a: Behavior, on: bool) {
        self.behaviors[a.index()] = on;
    }

    pub fn tool_pet(&self, tool: Tool) -> &str {
        &self.tool_pets[tool.index()]
    }

    pub fn to_text(&self) -> String {
        let pet = |p: &str| if p.is_empty() { "none".to_string() } else { p.to_string() };
        format!(
            "# Taskbar Companions settings. You can edit this file while the app is closed,\n\
             # or use Settings from the tray icon.\n\
             #\n\
             # pets               which pets are out, comma separated:\n\
             #                    mochi, ember, bolt, pip, biscuit, nori, moss,\n\
             #                    clover, bao, fig, pebble, bramble, sesame,\n\
             #                    olive, lumi, puddle, lazlo, praline,\n\
             #                    comet, squiggle, mallow\n\
             # claude, codex, antigravity, opencode, hermes\n\
             #                    pet that works while that coding tool works (or none)\n\
             # size               {SIZE_MIN} to {SIZE_MAX}\n\
             # theme              system, light or dark\n\
             # screen             main, all (spread the pets out) or a number,\n\
             #                    counting screens from the left\n\
             # break_reminder     minutes between break reminders, 0 to turn off\n\
             # click_through      true lets every click go to the window below\n\
             # pet_sounds         true or false, little sounds when pets fall, cheer and so on\n\
             # sound_volume       quiet, medium or loud\n\
             # dance_to_music ... sleepy_at_night\n\
             #                    true or false, the things pets do on their own\n\n\
             pets = {}\n\
             {}\
             size = {}\n\
             screen = {}\n\
             theme = {}\n\
             hide_in_fullscreen = {}\n\
             break_reminder = {}\n\
             click_through = {}\n\
             check_for_updates = {}\n\
             pet_sounds = {}\n\
             sound_volume = {}\n\
             {}",
            self.pets.join(", "),
            Tool::ALL.iter().map(|t| format!("{} = {}\n", t.key(), pet(&self.tool_pets[t.index()]))).collect::<String>(),
            self.size,
            self.screen.key(),
            self.theme.key(),
            self.hide_in_fullscreen,
            self.break_minutes,
            self.ghost,
            self.check_updates,
            self.sounds,
            VOLUMES[self.sound_volume.min(VOLUMES.len() - 1)].0,
            Behavior::ALL.iter().map(|a| format!("{} = {}\n", a.key(), self.does(*a))).collect::<String>(),
        )
    }
}

/// Things the app remembers between runs that aren't settings.
#[derive(Clone, Default, PartialEq, Debug)]
pub struct Saved {
    pub happiness: BTreeMap<String, f32>,
    /// The newest release we've already told you about, so we only nag once.
    pub announced: String,
    /// The version whose "what's new" page you've already seen.
    pub seen_version: String,
}

impl Saved {
    pub fn parse(text: &str) -> Saved {
        let mut s = Saved::default();
        for (k, v) in parse_ini(text) {
            if let Some(id) = k.strip_prefix("happiness.") {
                if let Ok(h) = v.parse::<f32>() {
                    s.happiness.insert(id.to_string(), h.clamp(0.0, 100.0));
                }
            } else if k == "announced" {
                s.announced = v;
            } else if k == "seen_version" {
                s.seen_version = v;
            }
        }
        s
    }

    pub fn to_text(&self) -> String {
        let mut out = String::from("# Kept by Taskbar Companions between runs.\n");
        for (id, h) in &self.happiness {
            out.push_str(&format!("happiness.{id} = {h:.0}\n"));
        }
        if !self.announced.is_empty() {
            out.push_str(&format!("announced = {}\n", self.announced));
        }
        if !self.seen_version.is_empty() {
            out.push_str(&format!("seen_version = {}\n", self.seen_version));
        }
        out
    }
}

#[cfg(test)]
mod screen_tests {
    use super::*;

    fn d(x: i32, main: bool) -> Display {
        Display { x, y: 0, w: 1000, h: 800, main }
    }

    #[test]
    fn picks_a_screen() {
        // listed out of order, the main one in the middle
        let ds = [d(1000, false), d(0, true), d(-1000, false)];
        assert_eq!(Screen::Main.home(&ds, 3), Some((500, 400)));
        assert_eq!(Screen::Number(0).home(&ds, 0), Some((-500, 400)));
        assert_eq!(Screen::Number(2).home(&ds, 0), Some((1500, 400)));
        // a screen that's been unplugged falls back to the main one
        assert_eq!(Screen::Number(7).home(&ds, 0), Some((500, 400)));
        let spread: Vec<_> = (0..4).map(|i| Screen::Every.home(&ds, i).unwrap().0).collect();
        assert_eq!(spread, [500, 1500, -500, 500]);
        assert_eq!(Screen::Main.home(&[], 0), None);
    }

    #[test]
    fn screen_round_trips() {
        for s in [Screen::Main, Screen::Every, Screen::Number(0), Screen::Number(2)] {
            let c = Config { screen: s, ..Config::default() };
            assert_eq!(Config::parse(&c.to_text(), &[]).screen, s);
        }
        assert_eq!(Config::parse("screen = 0", &[]).screen, Screen::Main);
        assert_eq!(Config::parse("screen = Spread", &[]).screen, Screen::Every);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const KNOWN: [&str; 3] = ["mochi", "bolt", "pip"];

    #[test]
    fn round_trip() {
        let c = Config {
            pets: vec!["pip".into(), "mochi".into()],
            tool_pets: ["pip".into(), String::new(), "mochi".into(), "bolt".into(), String::new()],
            size: 5,
            theme: Theme::Dark,
            hide_in_fullscreen: false,
            break_minutes: 45,
            ghost: true,
            check_updates: false,
            sounds: false,
            sound_volume: 2,
            behaviors: [true, true, false, true, false, true, false, false, true, false, true, false, true, false],
            screen: Screen::Number(1),
        };
        assert_eq!(Config::parse(&c.to_text(), &KNOWN), c);
    }

    #[test]
    fn forgiving() {
        let c = Config::parse("pets = Mochi, nobody, mochi ,bolt\nsize = 40\ntheme = purple\nclick_through = maybe\n", &KNOWN);
        assert_eq!(c.pets, vec!["mochi", "bolt"]);
        assert_eq!(c.size, SIZE_MAX);
        assert_eq!(c.theme, Theme::System);
        assert!(!c.ghost);
        assert_eq!(Config::parse("", &KNOWN), Config::default());
        assert_eq!(Config::parse("claude = none", &KNOWN).tool_pet(Tool::Claude), "");
        assert_eq!(Config::parse("claude = ghostly", &KNOWN).tool_pet(Tool::Claude), "bolt");
        assert_eq!(Config::parse("hermes = pip", &KNOWN).tool_pet(Tool::Hermes), "pip");
        let c = Config::parse("dance_to_music = off\nwander = nope", &KNOWN);
        assert!(!c.does(Behavior::Dance));
        assert!(c.does(Behavior::Wander));
    }

    #[test]
    fn joining_in_with_apps_starts_off() {
        assert!(!Config::default().does(Behavior::Apps));
        // a settings file from an older version has no line for it, so it stays off
        let old = Config::parse("pets = mochi\ndance_to_music = true\n", &KNOWN);
        assert!(!old.does(Behavior::Apps));
        assert!(old.does(Behavior::Dance));
        let on = Config::parse("join_in_with_apps = true\n", &KNOWN);
        assert!(on.does(Behavior::Apps));
    }

    #[test]
    fn sound_settings() {
        let c = Config::default();
        assert!(c.sounds);
        assert!(c.volume() > 0.0 && c.volume() < 0.5, "starts on and quiet");
        let c = Config::parse("pet_sounds = off\nsound_volume = loud", &KNOWN);
        assert_eq!(c.volume(), 0.0);
        assert_eq!(c.sound_volume, 2);
        assert_eq!(Config::parse("sound_volume = deafening", &KNOWN).sound_volume, 0);
    }

    #[test]
    fn saved_round_trip() {
        let mut s = Saved::default();
        s.happiness.insert("mochi".into(), 64.0);
        s.announced = "v1.1.0".into();
        s.seen_version = "1.1.0".into();
        assert_eq!(Saved::parse(&s.to_text()), s);
    }
}
