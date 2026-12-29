//! Every page, drawn and clicked without a window.

use std::collections::BTreeMap;

use super::*;
use crate::stats::{Joined, Tally};

struct Home {
    plain: Vec<Sheet>,
    sheets: Vec<Sheet>,
    fx: Sheet,
    wardrobe: Wardrobe,
    cfg: Config,
    saved: Saved,
    stats: Stats,
    update: UpdateState,
    dark: bool,
}

impl Home {
    fn new() -> Home {
        let plain = crate::sprite::load_built_in();
        let known: Vec<&str> = plain.iter().map(|p| p.id.as_str()).collect();
        let cfg = Config::parse("pets = mochi, biscuit, yuzu, pip, sunny\nseason = winter", &known);
        let wardrobe = Wardrobe::load();
        let mut stats = Stats::default();
        for (n, id) in ["mochi", "biscuit", "yuzu", "pip", "sunny"].into_iter().enumerate() {
            for i in 0..4000u32 {
                let j = match (i as usize * 7 + n * 3) % 20 {
                    0..=6 => Some(Joined::Music),
                    7..=9 => Some(Joined::Videos),
                    10..=12 => Some(Joined::Coding),
                    13 => Some(Joined::Games),
                    14 => Some(Joined::You),
                    _ => None,
                };
                let tally = Tally { beats: 3, pats: (i % 40 == 0) as u32, treats: (i % 300 == 0) as u32 };
                stats.count(id, 6.0 + n as f64, j, i % 11 == 0, tally, 20_440 + i / 290);
            }
        }
        let mut h = Home {
            sheets: Vec::new(),
            plain,
            fx: crate::sprite::load_effects(),
            wardrobe,
            cfg,
            saved: Saved::default(),
            stats,
            update: UpdateState::UpToDate,
            dark: false,
        };
        h.dress();
        h
    }

    fn dress(&mut self) {
        self.sheets = self.plain.iter().map(|p| looks::dress(p, &self.cfg.look(&p.id), &self.wardrobe)).collect();
    }

    fn facts(&self) -> Facts<'_> {
        let find = |id: &String| self.sheets.iter().position(|s| s.id == *id);
        let out = self.cfg.pets.iter().filter_map(find).map(|sheet| Out { sheet, happiness: 84.0, mood: Mood::Cheerful }).collect();
        Facts {
            sheets: &self.sheets,
            plain: &self.plain,
            fx: &self.fx,
            wardrobe: &self.wardrobe,
            cfg: &self.cfg,
            saved: &self.saved,
            stats: &self.stats,
            out,
            beat: Beat { level: 0.5, bpm: 118.0, next: 0.2, count: 6, sure: 0.9, hit: false },
            hearing: Hearing::Listening,
            update: &self.update,
            store: false,
            autostart: true,
            screens: 2,
            focus_left: None,
            paused: false,
            hour: 16.6,
            month: 12,
            today: 20_453,
            dark: self.dark,
            still: false,
        }
    }
}

/// About as wide as Segoe UI sets it.
fn rough(font: Font, s: &str) -> f32 {
    s.chars().count() as f32 * font.size().0 * 0.52
}

const ALL: [Tab; 12] = [
    Tab::Pets,
    Tab::DressUp,
    Tab::Diary,
    Tab::Habits,
    Tab::Sound,
    Tab::Computer,
    Tab::Coding,
    Tab::Seasons,
    Tab::General,
    Tab::News,
    Tab::About,
    Tab::Welcome,
];

fn settle(home: &Home, s: &mut State, k: f32, measure: &dyn Fn(Font, &str) -> f32) -> (Canvas, Drawn) {
    let mut c = Canvas::new((W * k) as i32, (H * k) as i32);
    let mut d = draw(&mut c, k, 0.03, &home.facts(), s, measure);
    for _ in 0..40 {
        d = draw(&mut c, k, 0.03, &home.facts(), s, measure);
    }
    (c, d)
}

/// Every page and drawer, with somebody in particular's diary as well.
fn everywhere(home: &Home) -> Vec<State> {
    let mut all: Vec<State> = ALL.into_iter().map(|t| State::new(t, 0, 7)).collect();
    for d in [Drawer::Coat, Drawer::Eyes, Drawer::Hat, Drawer::Face, Drawer::Clothes, Drawer::Carry, Drawer::Own] {
        for id in ["mochi", "yuzu", "pickle"] {
            let mut s = State::new(Tab::DressUp, home.facts().find(id).unwrap(), 7);
            s.drawer = d;
            all.push(s);
        }
    }
    let mut one = State::new(Tab::Diary, 0, 7);
    one.diary = Some(3);
    all.push(one);
    all
}

fn paint(home: &Home, s: &mut State, k: f32) -> Drawn {
    let mut c = Canvas::new((W * k) as i32, (H * k) as i32);
    draw(&mut c, k, 0.03, &home.facts(), s, &rough)
}

#[test]
fn text_stays_inside_the_window_and_is_never_empty() {
    // DrawTextW crashed the app once on an empty string
    let mut home = Home::new();
    for size in [1.0f32, 1.25, 2.0] {
        for mut s in everywhere(&home) {
            home.dark = !home.dark;
            for down in [0.0, 5000.0] {
                paint(&home, &mut s, size);
                s.scroll_to = down;
                s.scroll = s.scroll_to.min(s.max_scroll);
                let d = paint(&home, &mut s, size);
                assert!(!d.texts.is_empty());
                let (w, h) = ((W * size) as i32, (H * size) as i32);
                for t in &d.texts {
                    assert!(!t.text.is_empty(), "{:?}", s.tab);
                    assert!(t.at.l >= 0 && t.at.r <= w + 8, "{:?} at {size}: {:?} {}", s.tab, t.at, t.text);
                    assert!(t.at.b >= 0 && t.at.t <= h, "{:?} at {size}: {:?} {}", s.tab, t.at, t.text);
                }
            }
        }
    }
}

#[test]
fn everything_clickable_can_be_clicked() {
    let home = Home::new();
    for mut s in everywhere(&home) {
        let d = paint(&home, &mut s, 1.0);
        assert!(d.hits.len() > 3, "{:?}", s.tab);
        for (area, hit) in d.hits {
            assert!(area.r > area.l && area.b > area.t, "{hit:?} has no size");
            s.cursor = ((area.l + 1) as f32, (area.t + 1) as f32);
            s.hover = Some(hit);
            s.press(Some(hit));
            paint(&home, &mut s, 1.0);
            assert_eq!(s.let_go(), Some(hit));
            let tab = s.tab;
            s.act(hit, &home.facts());
            paint(&home, &mut s, 1.0);
            s.go(tab);
        }
    }
}

#[test]
fn every_habit_has_one_switch() {
    let home = Home::new();
    let mut found: Vec<Behavior> = Vec::new();
    for tab in [Tab::Habits, Tab::Sound, Tab::Computer] {
        let mut s = State::new(tab, 0, 7);
        let mut here: Vec<Behavior> = Vec::new();
        for _ in 0..12 {
            for (_, h) in paint(&home, &mut s, 1.0).hits {
                if let Hit::Does(b) = h {
                    if !here.contains(&b) {
                        here.push(b);
                    }
                }
            }
            s.scroll_by(200.0);
            s.scroll = s.scroll_to;
        }
        found.extend(here);
    }
    assert_eq!(found.len(), Behavior::ALL.len(), "{found:?}");
    for b in Behavior::ALL {
        assert!(found.contains(&b), "{b:?} is nowhere to be found");
    }
}

#[test]
fn the_keyboard_gets_everywhere() {
    let home = Home::new();
    let mut s = State::new(Tab::General, 0, 7);
    let hits = paint(&home, &mut s, 1.0).hits;
    let mut seen = Vec::new();
    for _ in 0..hits.len() {
        s.step_focus(&hits, false);
        seen.push(s.focus.unwrap());
    }
    for (_, h) in &hits {
        assert!(seen.contains(h), "{h:?}");
    }
    s.focus = None;
    s.step_focus(&hits, true);
    let last = s.focus;
    s.step_focus(&hits, false);
    assert_ne!(s.focus, last);
}

#[test]
fn things_settle_down() {
    // a window nobody touches mustn't keep drawing sixty times a second
    let home = Home::new();
    for tab in [Tab::General, Tab::Computer, Tab::Coding, Tab::About, Tab::DressUp, Tab::Diary, Tab::Habits] {
        let mut s = State::new(tab, 0, 7);
        for _ in 0..60 {
            paint(&home, &mut s, 1.0);
        }
        let again = paint(&home, &mut s, 1.0).again;
        assert!(again <= Again::Gently, "{tab:?} wants {again:?}");
    }
}

#[test]
fn the_menu_fits_what_is_in_it() {
    let mut home = Home::new();
    for pets in ["", "mochi", "mochi, biscuit, yuzu, pip, sunny, rio, kai, onyx, bolt"] {
        for tag in ["", "v2.0.0"] {
            home.update = if tag.is_empty() { UpdateState::Idle } else { UpdateState::Available { tag: tag.into(), url: String::new() } };
            home.cfg.pets = pets.split(", ").filter(|p| !p.is_empty()).map(str::to_string).collect();
            let f = home.facts();
            for about in [None, f.out.first().map(|o| o.sheet)] {
                let h = menu::height(&f, about);
                let mut c = Canvas::new(menu::W as i32, h as i32);
                let mut s = State::new(Tab::Pets, 0, 7);
                s.about = about;
                let d = menu::draw(&mut c, 1.0, 0.03, &f, &mut s, &rough);
                let end = d.hits.iter().map(|(a, _)| a.b).max().unwrap();
                assert!((h - end as f32 - 8.0).abs() < 6.0, "{pets:?}: {h} but it ends at {end}");
                assert!(d.hits.iter().all(|(a, _)| a.l >= 0 && a.r <= menu::W as i32));
                assert!(d.hits.iter().any(|(_, h)| *h == Hit::Quit));
            }
        }
    }
}

/// How long each page takes to draw: `cargo test --release ui::tests::speed -- --ignored --nocapture`.
#[test]
#[ignore]
fn speed() {
    let home = Home::new();
    for k in [1.0, 1.5, 2.0] {
        for tab in ALL {
            let mut s = State::new(tab, 0, 7);
            let mut c = Canvas::new((W * k) as i32, (H * k) as i32);
            for _ in 0..30 {
                draw(&mut c, k, 0.03, &home.facts(), &mut s, &rough);
            }
            let from = std::time::Instant::now();
            for _ in 0..60 {
                draw(&mut c, k, 0.03, &home.facts(), &mut s, &rough);
            }
            print!("{tab:?} {:.1}  ", from.elapsed().as_secs_f64() * 1000.0 / 60.0);
        }
        println!("ms at {k}");
    }
}

/// Draws the pages to look at: `OUT=/tmp/ui SCALE=1.5 cargo test ui::tests::pictures -- --ignored`.
/// Each comes as a picture and a list of its text, which `tools/ui-preview.py`
/// puts together. Lines for the config file go in `CFG`.
#[test]
#[ignore]
fn pictures() {
    let dir = std::env::var("OUT").unwrap_or_else(|_| "/tmp/ui".into());
    let k: f32 = std::env::var("SCALE").ok().and_then(|s| s.parse().ok()).unwrap_or(1.5);
    let widths = std::fs::read_to_string(format!("{dir}/widths.tsv")).unwrap_or_default();
    let widths: BTreeMap<(String, char), f32> = (widths.lines())
        .filter_map(|l| {
            let mut p = l.split('\t');
            Some(((p.next()?.to_string(), p.next()?.chars().next()?), p.next()?.parse().ok()?))
        })
        .collect();
    let measure = |font: Font, s: &str| -> f32 {
        s.chars().map(|c| widths.get(&(format!("{font:?}"), c)).copied().unwrap_or(font.size().0 * 0.52)).sum()
    };
    let only = std::env::var("ONLY").unwrap_or_default();
    let mut home = Home::new();
    if let Ok(cfg) = std::env::var("CFG") {
        let known: Vec<&str> = home.plain.iter().map(|p| p.id.as_str()).collect();
        home.cfg = Config::parse(&cfg, &known);
        home.dress();
    }
    for dark in [false, true] {
        home.dark = dark;
        let mut shots: Vec<(String, State)> = Vec::new();
        for tab in ALL {
            shots.push((format!("{tab:?}"), State::new(tab, home.facts().find("mochi").unwrap_or(0), 7)));
        }
        for d in [Drawer::Eyes, Drawer::Hat, Drawer::Clothes, Drawer::Carry, Drawer::Own] {
            let who = if d == Drawer::Carry { "yuzu" } else { "mochi" };
            let mut s = State::new(Tab::DressUp, home.facts().find(who).unwrap_or(0), 7);
            s.drawer = d;
            shots.push((format!("DressUp-{d:?}"), s));
        }
        let mut one = State::new(Tab::Diary, 0, 7);
        one.diary = home.facts().find("mochi");
        shots.push(("Diary-one".into(), one));
        // the menu and the card, which are windows of their own
        for (name, about, tag) in [("Menu-all", None, ""), ("Menu-one", home.facts().find("yuzu"), ""), ("Card", None, "v1.9.1")] {
            if !only.is_empty() && !only.split(',').any(|o| name.starts_with(o)) {
                continue;
            }
            let mut s = State::new(Tab::Pets, 0, 7);
            s.about = about;
            s.hover = if tag.is_empty() { Some(Hit::Treat) } else { None };
            let f = home.facts();
            let (w, h) = if tag.is_empty() { (menu::W, menu::height(&f, about)) } else { menu::CARD };
            let mut c = Canvas::new((w * k) as i32, (h * k) as i32);
            let mut d = Vec::new();
            for _ in 0..20 {
                let one = if tag.is_empty() {
                    menu::draw(&mut c, k, 0.03, &f, &mut s, &measure)
                } else {
                    menu::draw_card(&mut c, k, 0.03, &f, &mut s, tag, &measure)
                };
                d = one.texts;
            }
            save(&dir, name, dark, &c, &d);
        }
        for (name, mut s) in shots {
            if !only.is_empty() && !only.split(',').any(|o| name.starts_with(o)) {
                continue;
            }
            for (part, down) in [("", 0.0), ("-down", 480.0)] {
                if part == "-down" && s.max_scroll < 40.0 {
                    continue;
                }
                s.scroll_to = down;
                s.scroll = down;
                let (c, d) = settle(&home, &mut s, k, &measure);
                save(&dir, &format!("{name}{part}"), dark, &c, &d.texts);
            }
        }
    }
}

fn save(dir: &str, name: &str, dark: bool, c: &Canvas, texts: &[Text]) {
    let file = format!("{dir}/{name}-{}", if dark { "dark" } else { "light" });
    let mut ppm = format!("P6\n{} {}\n255\n", c.w, c.h).into_bytes();
    for p in &c.px {
        ppm.extend([(p >> 16) as u8, (p >> 8) as u8, *p as u8]);
    }
    std::fs::write(format!("{file}.ppm"), ppm).unwrap();
    let lines: Vec<String> = (texts.iter())
        .map(|t| {
            let (a, z) = t.clip.unwrap_or((0, c.h));
            let colour = t.colour & 0xff_ffff;
            format!("{:?}\t{:?}\t{}\t{}\t{}\t{}\t{colour:06x}\t{a}\t{z}\t{}", t.font, t.align, t.at.l, t.at.t, t.at.r, t.at.b, t.text)
        })
        .collect();
    std::fs::write(format!("{file}.txt"), lines.join("\n")).unwrap();
}
