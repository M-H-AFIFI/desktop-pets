//! Settings live in a small text file so they're easy to read and change by
//! hand: `%APPDATA%\desktop-pets\config.ini`. The Settings window writes the
//! same file. Unknown keys and bad values are ignored rather than fatal.

use std::collections::BTreeMap;

use crate::activity::Tool;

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
        c
    }

    pub fn tool_pet(&self, tool: Tool) -> &str {
        &self.tool_pets[tool.index()]
    }

    pub fn to_text(&self) -> String {
        let pet = |p: &str| if p.is_empty() { "none".to_string() } else { p.to_string() };
        format!(
            "# Desktop Pets settings. You can edit this file while the app is closed,\n\
             # or use Settings from the tray icon.\n\
             #\n\
             # pets               which pets are out, comma separated:\n\
             #                    mochi, ember, bolt, pip, biscuit, nori, moss,\n\
             #                    clover, bao, fig, pebble, bramble\n\
             # claude, codex, antigravity, opencode, hermes\n\
             #                    pet that works while that coding tool works (or none)\n\
             # size               {SIZE_MIN} to {SIZE_MAX}\n\
             # theme              system, light or dark\n\
             # break_reminder     minutes between break reminders, 0 to turn off\n\
             # click_through      true lets every click go to the window below\n\n\
             pets = {}\n\
             {}\
             size = {}\n\
             theme = {}\n\
             hide_in_fullscreen = {}\n\
             break_reminder = {}\n\
             click_through = {}\n\
             check_for_updates = {}\n",
            self.pets.join(", "),
            Tool::ALL.iter().map(|t| format!("{} = {}\n", t.key(), pet(&self.tool_pets[t.index()]))).collect::<String>(),
            self.size,
            self.theme.key(),
            self.hide_in_fullscreen,
            self.break_minutes,
            self.ghost,
            self.check_updates,
        )
    }
}

/// Things the app remembers between runs that aren't settings.
#[derive(Clone, Default, PartialEq, Debug)]
pub struct Saved {
    pub happiness: BTreeMap<String, f32>,
    /// The newest release we've already told you about, so we only nag once.
    pub announced: String,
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
            }
        }
        s
    }

    pub fn to_text(&self) -> String {
        let mut out = String::from("# Kept by Desktop Pets between runs.\n");
        for (id, h) in &self.happiness {
            out.push_str(&format!("happiness.{id} = {h:.0}\n"));
        }
        if !self.announced.is_empty() {
            out.push_str(&format!("announced = {}\n", self.announced));
        }
        out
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
    }

    #[test]
    fn saved_round_trip() {
        let mut s = Saved::default();
        s.happiness.insert("mochi".into(), 64.0);
        s.announced = "v1.1.0".into();
        assert_eq!(Saved::parse(&s.to_text()), s);
    }
}
