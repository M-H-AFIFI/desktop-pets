//! Weather and seasonal clothes.

use crate::raster::mix;
use crate::season::{Dressing, Season};
use crate::ui::diorama::Outside;
use crate::ui::kit::{Font, Ui};
use crate::ui::{Again, Facts, Hit, State, CW, X};

const SCENE: f32 = 186.0;
const CELL: f32 = 3.0;

pub fn draw(ui: &mut Ui, f: &Facts, s: &mut State, top: f32, dt: f32, again: &mut Again) -> f32 {
    let pal = ui.pal;
    *again = Again::Often;
    // what the cursor is on is what the picture shows
    let look = match s.hover {
        Some(Hit::Season(d)) => d,
        _ => f.cfg.season,
    };
    let season = look.season(f.month, f.cfg.south);
    if ui.visible(top, SCENE) {
        let k = ui.k;
        let cell = (CELL * k).round().max(1.0);
        let (w, h) = ((CW * k / cell).ceil() as i32, (SCENE * k / cell).ceil() as i32);
        let out = Outside { season, air: f.cfg.season_air, ..f.outside() };
        let ids: Vec<&str> = f.cfg.pets.iter().map(String::as_str).collect();
        s.crowd.follow(&ids, f.sheets, w as f32, &mut s.rng);
        s.crowd.step(dt.min(0.05), w as f32, out.night(), &mut s.rng);
        s.scene.paint(w, h, &out, s.t, dt);
        // dressed for the picture, which may not be the season they're in
        let dressed = s.season_looks(f, season);
        s.crowd.paint(&mut s.scene, &dressed);
        ui.shadow(X, top, CW, SCENE, 18.0, 5.0);
        let clip = ui.clip_box(X, top, CW, SCENE);
        ui.c.picture(&s.scene.low, X * k, top * k, CW * k, SCENE * k, 18.0 * k, cell as i32, (clip[1], clip[3]));
    }
    let mut y = top + SCENE + 16.0;

    let gap = 10.0;
    let w = (CW - gap * 5.0) / 6.0;
    let h = 104.0;
    s.small.resize_with(Dressing::ALL.len(), Default::default);
    for (n, d) in Dressing::ALL.into_iter().enumerate() {
        let x = X + n as f32 * (w + gap);
        if !ui.visible(y - 2.0, h + 6.0) {
            continue;
        }
        let warm = ui.tile(x, y, w, h, f.cfg.season == d, Hit::Season(d));
        let ty = y - warm;
        let k = ui.k;
        let cell = (2.0 * k).round().max(1.0);
        let (pw, ph) = (w - 10.0, 64.0);
        let season = d.season(f.month, f.cfg.south);
        let small = &mut s.small[n];
        // midday in all of them, or at night they'd look the same
        let out = Outside { season, air: true, hour: 11.0, dark: f.dark };
        small.paint((pw * k / cell).ceil() as i32, (ph * k / cell).ceil() as i32, &out, s.t + n as f32 * 3.0, dt);
        let clip = ui.clip_box(x + 5.0, ty + 5.0, pw, ph);
        ui.c.picture(&small.low, (x + 5.0) * k, (ty + 5.0) * k, pw * k, ph * k, 8.0 * k, cell as i32, (clip[1], clip[3]));
        let on = f.cfg.season == d;
        let name = if d == Dressing::Calendar { "Calendar" } else { d.title() };
        ui.centre(
            x,
            ty + 72.0,
            w,
            28.0,
            name,
            if on { Font::Strong } else { Font::Body },
            if on { pal.text } else { mix(pal.subtext, pal.text, warm) },
        );
    }
    y += h + 20.0;

    let on = f.cfg.season != Dressing::Off;
    let now = f.season();
    let line = match (f.cfg.season, now) {
        (Dressing::Off, _) => "Off. Your desktop looks the same all year round.".to_string(),
        (Dressing::Calendar, Some(s)) => format!("It's {} now, and it changes by itself.", s.title().to_lowercase()),
        (_, Some(Season::Winter)) => "Winter, for as long as you like. The snow never needs shovelling.".into(),
        (_, Some(Season::Spring)) => "Spring, for as long as you like. No hay fever.".into(),
        (_, Some(Season::Summer)) => "Summer, for as long as you like. Fireflies come out after dark.".into(),
        (_, Some(Season::Autumn)) => "Autumn, for as long as you like. Mind the leaf piles.".into(),
        _ => String::new(),
    };
    ui.left(X + 2.0, y - 6.0, CW, 22.0, &line, Font::Body, pal.subtext);
    y += 26.0;
    if !on {
        return y;
    }
    let row = 62.0;
    let (what, about) = match now {
        Some(Season::Winter) => ("Falling snow", "It settles on the taskbar, and they leave footprints in it"),
        Some(Season::Spring) => ("Petals and flowers", "Flowers grow along the taskbar and bend when somebody walks by"),
        Some(Season::Summer) => ("Seeds and fireflies", "Dandelion seeds by day, fireflies once it's dark"),
        _ => ("Falling leaves", "They pile up on the taskbar until somebody runs through them"),
    };
    let calendar = f.cfg.season == Dressing::Calendar;
    ui.card(X, y, CW, row * if calendar { 3.0 } else { 2.0 });
    ui.switch_row(X, y, CW, row, what, about, f.cfg.season_air, Hit::SeasonAir);
    y += row;
    ui.divider(X + 20.0, y, CW - 40.0);
    let clothes = match now {
        Some(Season::Winter) => "Scarves and woolly hats, for pets with nothing on",
        Some(Season::Spring) => "Flower crowns, for pets with nothing on",
        Some(Season::Summer) => "Sun hats and sunglasses, for pets with nothing on",
        _ => "Cardigans and leaf hats, for pets with nothing on",
    };
    ui.switch_row(X, y, CW, row, "Clothes for the season", clothes, f.cfg.season_clothes, Hit::SeasonClothes);
    y += row;
    if calendar {
        ui.divider(X + 20.0, y, CW - 40.0);
        ui.switch_row(X, y, CW, row, "I live south of the equator", "Where July is winter", f.cfg.south, Hit::South);
        y += row;
    }
    let text = "Clicks go straight through it, and it gets out of the way when something's full screen.";
    super::habits::note(ui, y + 14.0, "flake", text)
}
