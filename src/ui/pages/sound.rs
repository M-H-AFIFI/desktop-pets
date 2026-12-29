//! What they dance to, how they hear it, and how loud they are themselves.

use super::habits::note;
use crate::config::{Behavior, DanceTo};
use crate::raster::mix;
use crate::ui::kit::{body_colour, frame, Font, Ui};
use crate::ui::{Again, Facts, Hearing, Hit, State, CW, X};

/// What the switch says about listening. The README and the Store page say
/// the same thing.
pub const LISTENING: &str = "To find the beat, the app listens to what your PC is playing while the pets dance. \
     It works that out in memory and forgets it straight away. No sound is ever saved, and none of it leaves your PC. \
     Your microphone isn't used.";

/// The apps on the dancing list: the ones you've ticked, then any others
/// that have played something.
pub fn dance_list(f: &Facts, heard: &[String]) -> Vec<String> {
    let mut list = f.cfg.dance_apps.clone();
    list.extend(heard.iter().filter(|h| !f.cfg.dance_apps.contains(h)).cloned());
    list
}

/// `spotify` as `Spotify`, with proper names for the usual suspects.
pub fn app_title(app: &str) -> String {
    let known = [
        ("msedge", "Microsoft Edge"),
        ("chrome", "Google Chrome"),
        ("firefox", "Firefox"),
        ("vlc", "VLC"),
        ("wmplayer", "Windows Media Player"),
        ("microsoft.media.player", "Media Player"),
        ("applemusic", "Apple Music"),
        ("itunes", "iTunes"),
        ("foobar2000", "foobar2000"),
        ("aimp", "AIMP"),
        ("mpv", "mpv"),
        ("obs64", "OBS Studio"),
    ];
    if let Some(&(_, t)) = known.iter().find(|(k, _)| *k == app) {
        return t.to_string();
    }
    let mut c = app.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
}

pub fn draw(ui: &mut Ui, f: &Facts, s: &State, top: f32, again: &mut Again) -> f32 {
    let dances = f.cfg.does(Behavior::Dance);
    let mut y = beat_card(ui, f, s, top, again) + 16.0;

    let row = 62.0;
    let picked = f.cfg.dance_to == DanceTo::Picked;
    let list = dance_list(f, &s.heard);
    let small = 46.0;
    let rows = if !dances { 0.0 } else { row * 2.0 + if picked { small * list.len().max(1) as f32 } else { 0.0 } };
    ui.card(X, y, CW, row + rows);
    ui.switch_row(X, y, CW, row, Behavior::Dance.title(), Behavior::Dance.about(), dances, Hit::Does(Behavior::Dance));
    let mut ry = y + row;
    if dances {
        ui.divider(X + 20.0, ry, CW - 40.0);
        let about = "They listen for the beat and step on it. Off, they only go by how loud it is";
        ui.switch_row(X, ry, CW, row, "Keep time with the music", about, f.cfg.keep_time, Hit::KeepTime);
        ry += row;
        ui.divider(X + 20.0, ry, CW - 40.0);
        ui.row_text(X + 20.0, ry, 280.0, row, "Dance to", "Only Spotify, say, and not every ping");
        let hits = [Hit::DanceTo(DanceTo::Anything), Hit::DanceTo(DanceTo::Picked)];
        ui.choices(X + CW - 20.0, ry + 14.0, &["Any sound", "Only these apps"], picked as usize, &hits, true);
        ry += row;
        if picked {
            apps(ui, f, &list, ry, small);
        }
    }
    y += row + rows + 12.0;
    if dances && f.cfg.keep_time {
        y = note(ui, y, "lock", LISTENING) + 8.0;
    }
    y += 12.0;

    y = ui.heading(X + 2.0, y, "Their own voices");
    ui.card(X, y, CW, row * if f.cfg.sounds { 2.0 } else { 1.0 });
    ui.switch_row(X, y, CW, row, "Pet sounds", "Barks, ribbits, purrs and the odd snore", f.cfg.sounds, Hit::Sounds);
    y += row;
    if f.cfg.sounds {
        ui.divider(X + 20.0, y, CW - 40.0);
        ui.row_text(X + 20.0, y, 280.0, row, "Volume", "Quiet is about as loud as a mouse click");
        let hits = [Hit::Volume(0), Hit::Volume(1), Hit::Volume(2)];
        ui.choices(X + CW - 20.0, y + 14.0, &["Quiet", "Medium", "Loud"], f.cfg.sound_volume.min(2), &hits, true);
        y += row;
    }
    y
}

fn apps(ui: &mut Ui, f: &Facts, list: &[String], mut y: f32, h: f32) {
    let pal = ui.pal;
    if list.is_empty() {
        ui.divider(X + 20.0, y, CW - 40.0);
        ui.left(X + 20.0, y, CW - 40.0, h, "Nothing has played yet. Start some music and the app shows up here.", Font::Small, pal.subtext);
    }
    for (n, app) in list.iter().enumerate() {
        ui.divider(X + 20.0, y, CW - 40.0);
        ui.switch_row(X + 16.0, y, CW - 16.0, h, &app_title(app), "", f.cfg.dance_apps.contains(app), Hit::DanceApp(n));
        y += h;
    }
}

/// The band: whoever's out, dancing to what's playing now, with the beat
/// counted out next to them.
fn beat_card(ui: &mut Ui, f: &Facts, s: &State, y: f32, again: &mut Again) -> f32 {
    let pal = ui.pal;
    let h = 118.0;
    ui.card(X, y, CW, h);
    let playing = f.beat.level > 0.0 && f.hearing != Hearing::Nothing;
    let steady = playing && f.beat.steady();
    if playing && ui.visible(y, h) {
        *again = Again::Smoothly;
    }

    // the dancers
    let stage = (X + 8.0, y + 8.0, 236.0, h - 16.0);
    let base = mix(pal.surface, pal.accent, if pal.dark { 0.16 } else { 0.12 });
    ui.fade(stage.0, stage.1, stage.2, stage.3, 12.0, mix(base, pal.surface, 0.3), base);
    let mut out: Vec<usize> = f.cfg.pets.iter().filter_map(|id| f.find(id)).take(3).collect();
    if out.is_empty() {
        out.push(f.host());
    }
    let floor = stage.1 + stage.3 - 12.0;
    let clip = ui.clip_box(stage.0, stage.1, stage.2, stage.3);
    for (n, &i) in out.iter().enumerate() {
        let sheet = &f.sheets[i];
        let cx = stage.0 + stage.2 * (n as f32 + 1.0) / (out.len() as f32 + 1.0);
        let anim = sheet.anim(if playing { crate::draw::pick(sheet, "dance") } else { "idle" });
        let fr = if steady {
            // one frame a beat, so what you see is what they hear
            &anim.frames[f.beat.count as usize % anim.frames.len()]
        } else {
            frame(anim, s.t + n as f32 * 0.4)
        };
        let k = ui.k;
        ui.c.ellipse(cx * k, floor * k, 17.0 * k, 2.6 * k, if pal.dark { 0x4a00_0000 } else { 0x2220_1830 });
        let dip = if steady { (1.0 - f.beat.phase() * 3.0).max(0.0) * 0.08 } else { 0.0 };
        let colour = body_colour(sheet);
        let _ = colour;
        ui.sprite_in(fr, &sheet.palette, cx, floor, 3.0, (1.0 + dip, 1.0 - dip), 1.0, clip);
    }

    let x = X + 266.0;
    let (big, small) = match f.hearing {
        _ if !f.cfg.does(Behavior::Dance) => ("Sitting this one out".to_string(), "Dancing is switched off."),
        Hearing::Nothing => ("Nothing playing".to_string(), "Put something on and they'll get up."),
        _ if steady => (format!("{:.0} beats a minute", f.beat.bpm), "They've got it."),
        Hearing::Listening => ("Finding the beat".to_string(), "Give them a few bars."),
        Hearing::Loudness => ("Dancing along".to_string(), "Going by how loud it is."),
    };
    ui.left(x, y + 20.0, 300.0, 28.0, &big, Font::Number, pal.text);
    ui.left(x, y + 47.0, 340.0, 20.0, small, Font::Body, pal.subtext);
    // four dots, one for each beat of the bar
    for n in 0..4u32 {
        let on = steady && f.beat.count % 4 == n;
        let glow = if on { 1.0 - f.beat.phase() * 0.7 } else { 0.0 };
        let r = 5.0 + glow * 3.0;
        ui.dot(x + 8.0 + n as f32 * 24.0, y + 87.0, r, mix(mix(pal.surface, pal.text, 0.14), pal.accent, glow));
    }
    if f.hearing == Hearing::Listening {
        let label = "Listening";
        let w = ui.width(Font::Small, label) + 14.0;
        ui.tag(X + CW - w - 18.0, y + 18.0, label, mix(pal.surface, pal.accent, 0.18), pal.text);
    }
    y + h
}
