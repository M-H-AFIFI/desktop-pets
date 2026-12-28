//! Settings live in a small text file so they're easy to read and change by
//! hand: `%APPDATA%\desktop-pets\config.ini`. The Settings window writes the
//! same file. Unknown keys and bad values are ignored rather than fatal.

use std::collections::BTreeMap;

use crate::activity::Tool;
use crate::looks::{Look, Outfit, Pattern, SWATCHES};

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

/// What the pets dance along to.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DanceTo {
    /// Any sound at all.
    Anything,
    /// Only the apps ticked in Settings.
    Picked,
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
    /// How each pet is dressed up, by id. Pets left as they were drawn
    /// aren't in here.
    pub looks: BTreeMap<String, Look>,
    pub dance_to: DanceTo,
    /// With `DanceTo::Picked`, the programs whose sound counts, by name
    /// without `.exe`, in lower case.
    pub dance_apps: Vec<String>,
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
            looks: BTreeMap::new(),
            dance_to: DanceTo::Anything,
            dance_apps: Vec::new(),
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

/// A program's name as the settings keep it: `VLC.exe` is `vlc`.
pub fn app_key(name: &str) -> String {
    let a = name.trim().to_ascii_lowercase();
    a.strip_suffix(".exe").unwrap_or(&a).to_string()
}

/// `spotify, VLC.exe ,, mpv` as `["spotify", "vlc", "mpv"]`.
pub fn app_list(v: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for a in v.split(',').map(app_key) {
        if !a.is_empty() && !out.contains(&a) {
            out.push(a);
        }
    }
    out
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
        if let Some(v) = map.get("dance_to") {
            c.dance_to = if v.eq_ignore_ascii_case("picked") { DanceTo::Picked } else { DanceTo::Anything };
        }
        if let Some(v) = map.get("dance_apps") {
            c.dance_apps = app_list(v);
        }
        // name.mochi = Biscotti, coat.onyx = snow, outfit.rio = cap sky, ...
        for (k, v) in &map {
            let Some((part, id)) = k.split_once('.') else { continue };
            if !known.contains(&id) {
                continue;
            }
            let look = c.looks.entry(id.to_string()).or_default();
            match part {
                "name" => look.name = crate::looks::tidy_name(v),
                "coat" => {
                    let v = v.trim();
                    look.coat = if v.eq_ignore_ascii_case("natural") { String::new() } else { v.to_string() };
                }
                "pattern" => look.pattern = Pattern::from_key(v).unwrap_or_default(),
                "outfit" => {
                    let mut parts = v.split_whitespace();
                    look.outfit = parts.next().and_then(Outfit::from_key).unwrap_or_default();
                    if let Some(i) = parts.next().and_then(|n| SWATCHES.iter().position(|(s, _)| s.eq_ignore_ascii_case(n))) {
                        look.outfit_colour = i;
                    }
                }
                "dances" => look.dances = parse_bool(v).unwrap_or(true),
                _ => {}
            }
        }
        c.looks.retain(|_, l| !l.is_plain());
        c
    }

    pub fn look(&self, id: &str) -> Look {
        self.looks.get(id).cloned().unwrap_or_default()
    }

    pub fn set_look(&mut self, id: &str, look: Look) {
        if look.is_plain() {
            self.looks.remove(id);
        } else {
            self.looks.insert(id.to_string(), look);
        }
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
             #                    olive, lumi, kai, rio, gummy, toast, nimbus,\n\
             #                    blip, pom, onyx, bizzy, puddle, lazlo, praline,\n\
             #                    comet, squiggle, mallow, yuzu, taro, pickle,\n\
             #                    fudge, sunny\n\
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
             #                    true or false, the things pets do on their own\n\
             # dance_to           anything, or picked for only the apps in dance_apps\n\
             # dance_apps         program names, comma separated, such as spotify, vlc\n\
             # name.<pet>         a name of your own for that pet\n\
             # coat.<pet>         natural, a coat of its own or one of these colours:\n\
             #                    {}\n\
             # pattern.<pet>      none, spots, stripes, patch or socks\n\
             # outfit.<pet>       none, beanie, bow, party, crown, flower, cap,\n\
             #                    tophat or glasses, then a colour\n\
             # dances.<pet>       false keeps that pet out of the dancing\n\n\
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
             {}\
             dance_to = {}\n\
             dance_apps = {}\n\
             {}",
            SWATCHES.iter().map(|(n, _)| n.to_ascii_lowercase()).collect::<Vec<_>>().join(", "),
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
            if self.dance_to == DanceTo::Picked { "picked" } else { "anything" },
            self.dance_apps.join(", "),
            self.looks_text(),
        )
    }

    fn looks_text(&self) -> String {
        let mut out = String::new();
        let plain = Look::default();
        for (id, l) in &self.looks {
            if !l.name.is_empty() {
                out.push_str(&format!("name.{id} = {}\n", l.name));
            }
            if !l.coat.is_empty() {
                out.push_str(&format!("coat.{id} = {}\n", l.coat.to_ascii_lowercase()));
            }
            if l.pattern != plain.pattern {
                out.push_str(&format!("pattern.{id} = {}\n", l.pattern.key()));
            }
            if l.outfit != plain.outfit || l.outfit_colour != plain.outfit_colour {
                let colour = SWATCHES[l.outfit_colour.min(SWATCHES.len() - 1)].0.to_ascii_lowercase();
                out.push_str(&format!("outfit.{id} = {} {colour}\n", l.outfit.key()));
            }
            if !l.dances {
                out.push_str(&format!("dances.{id} = false\n"));
            }
        }
        out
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
            looks: BTreeMap::from([
                (
                    "pip".to_string(),
                    Look { name: "Wisp".into(), coat: "lilac".into(), outfit: Outfit::Bow, outfit_colour: 9, ..Look::default() },
                ),
                ("mochi".to_string(), Look { pattern: Pattern::Socks, dances: false, ..Look::default() }),
            ]),
            dance_to: DanceTo::Picked,
            dance_apps: vec!["spotify".into(), "vlc".into()],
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
    fn looks_are_read_forgivingly() {
        let c = Config::parse(
            "name.mochi =   Mittens  \ncoat.mochi = Snow\noutfit.mochi = crown leaf\npattern.mochi = zigzag\n\
             name.nobody = Ghost\ncoat.pip = natural\ndances.bolt = no\noutfit.pip = cape\n",
            &KNOWN,
        );
        let m = c.look("mochi");
        assert_eq!(m.name, "Mittens");
        assert_eq!(m.coat, "Snow");
        assert_eq!(m.outfit, Outfit::Crown);
        assert_eq!(SWATCHES[m.outfit_colour].0, "Leaf");
        assert_eq!(m.pattern, Pattern::None);
        assert!(!c.look("bolt").dances);
        // a coat put back to natural and an outfit nobody makes leave pip as drawn
        assert!(c.look("pip").is_plain());
        assert!(!c.looks.contains_key("pip"));
        assert!(!c.looks.contains_key("nobody"));
    }

    #[test]
    fn dance_apps_are_tidied() {
        let c = Config::parse("dance_to = Picked\ndance_apps = Spotify.exe, vlc,, VLC , mpv\n", &KNOWN);
        assert_eq!(c.dance_to, DanceTo::Picked);
        assert_eq!(c.dance_apps, vec!["spotify", "vlc", "mpv"]);
        assert_eq!(Config::parse("", &KNOWN).dance_to, DanceTo::Anything);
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
