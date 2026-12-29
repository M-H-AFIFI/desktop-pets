//! What the pets notice on the computer, each with its own switch.

use super::habits::note;
use crate::config::Behavior;
use crate::raster::mix;
use crate::ui::kit::Ui;
use crate::ui::{Again, Facts, Hit, CW, X};

pub const WINDOWS: [(Behavior, &str); 4] =
    [(Behavior::Apps, "window"), (Behavior::Climb, "home"), (Behavior::Taskbar, "screen"), (Behavior::Chime, "bell")];
pub const GOINGS_ON: [(Behavior, &str); 6] = [
    (Behavior::Battery, "battery"),
    (Behavior::Plugged, "plug"),
    (Behavior::Online, "wifi"),
    (Behavior::Volume, "sound"),
    (Behavior::Bin, "bin"),
    (Behavior::Downloads, "parcel"),
];

pub fn draw(ui: &mut Ui, f: &Facts, top: f32, again: &mut Again) -> f32 {
    *again = Again::Slowly;
    let mut y = ui.heading(X + 2.0, top, "Windows and apps");
    y = card(ui, f, y, &WINDOWS) + 24.0;
    y = ui.heading(X + 2.0, y, "Things that happen");
    y = card(ui, f, y, &GOINGS_ON) + 16.0;
    let text = "To join in with an app they read the name and title of the window you're using, and for downloads they count \
                the files in your Downloads folder. That's why both start switched off. None of it is written down or sent anywhere.";
    note(ui, y, "lock", text)
}

fn card(ui: &mut Ui, f: &Facts, y: f32, all: &[(Behavior, &str)]) -> f32 {
    let pal = ui.pal;
    let row = 62.0;
    ui.card(X, y, CW, row * all.len() as f32);
    for (n, &(b, icon)) in all.iter().enumerate() {
        let ry = y + n as f32 * row;
        if n > 0 {
            ui.divider(X + 20.0, ry, CW - 40.0);
        }
        let on = f.cfg.does(b);
        ui.switch_row(X + 52.0, ry, CW - 52.0, row, b.title(), b.about(), on, Hit::Does(b));
        ui.hit(X, ry, 52.0, row, Hit::Does(b));
        let lit = ui.motion.to(("lit", b), if on { 1.0 } else { 0.0 });
        let box_c = mix(mix(pal.surface, pal.text, 0.05), mix(pal.surface, pal.accent, if pal.dark { 0.2 } else { 0.13 }), lit);
        ui.fill(X + 16.0, ry + 11.0, 40.0, 40.0, 13.0, box_c);
        ui.icon_at(icon, X + 36.0, ry + 31.0, 2.0, [mix(pal.subtext, pal.text, lit), mix(pal.subtext, pal.accent, lit), box_c], false);
    }
    y + row * all.len() as f32
}
