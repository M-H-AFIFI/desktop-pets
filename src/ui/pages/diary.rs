//! What each pet has been up to: how long it's been out, what got it going,
//! and how you two are getting along.

use crate::raster::mix;
use crate::stats::{day_name, grouped, how_long, Joined, Page, DAYS};
use crate::ui::kit::{body_colour, frame, Font, Ui};
use crate::ui::{Facts, Hit, State, CW, X};

const LEFT: f32 = 252.0;
const GAP: f32 = 16.0;
const RX: f32 = X + LEFT + GAP;
const RW: f32 = CW - LEFT - GAP;

/// What the pet does in its picture: whatever it likes best.
fn favourite(p: &Page) -> &'static str {
    match p.ranked().first().map(|r| r.0) {
        Some(Joined::Music) => "dance",
        Some(Joined::Coding | Joined::Work | Joined::Making) => "work",
        Some(Joined::Videos | Joined::Browsing) => "sit",
        Some(Joined::Games | Joined::Chats | Joined::You) => "happy",
        None => "idle",
    }
}

pub fn draw(ui: &mut Ui, f: &Facts, s: &State, top: f32) -> f32 {
    let pal = ui.pal;
    if !f.cfg.stats {
        ui.card(X, top, CW, 150.0);
        let icon = [pal.subtext, pal.accent, pal.surface];
        ui.icon_at("diary", X + CW / 2.0, top + 36.0, 3.0, icon, false);
        ui.centre(X, top + 62.0, CW, 24.0, "The diary is closed", Font::Name, pal.text);
        let about = "Nobody's keeping count of anything. What was written before is still here, for when you open it again.";
        ui.text(X + 120.0, top + 88.0, CW - 240.0, 40.0, about, Font::Body, pal.subtext, crate::ui::kit::Align::WrapCentre);
        return keep(ui, f, s, top + 150.0 + GAP);
    }
    let mut y = match s.diary {
        Some(i) => one(ui, f, s, top, i),
        None => everyone(ui, f, s, top),
    };
    y += GAP;
    keep(ui, f, s, y)
}

fn one(ui: &mut Ui, f: &Facts, s: &State, top: f32, i: usize) -> f32 {
    let pal = ui.pal;
    let sheet = &f.sheets[i];
    let blank = Page::default();
    let page = f.stats.pets.get(&sheet.id).unwrap_or(&blank);
    let h = 318.0;
    ui.card(X, top, LEFT, h);
    let colour = mix(pal.surface, body_colour(sheet), if pal.dark { 0.3 } else { 0.32 });
    let anim = sheet.anim(crate::draw::pick(sheet, favourite(page)));
    ui.stage(frame(anim, s.t), &sheet.palette, (X + 8.0, top + 8.0, LEFT - 16.0, 134.0), colour, 5.0, 0.0);
    let mut y = top + 154.0;
    ui.centre(X, y, LEFT, 26.0, &sheet.name, Font::Number, pal.text);
    ui.centre(X, y + 26.0, LEFT, 20.0, page.friendship(), Font::Strong, mix(pal.accent, pal.text, 0.2));
    ui.text(X + 18.0, y + 50.0, LEFT - 36.0, 38.0, page.verdict(), Font::Body, pal.subtext, crate::ui::kit::Align::WrapCentre);
    y += 100.0;
    ui.divider(X + 18.0, y, LEFT - 36.0);
    let since = if page.since > 0 { format!("Moved in on {}", day_name(page.since)) } else { "Hasn't been out yet".into() };
    ui.centre(X, y + 10.0, LEFT, 20.0, &since, Font::Small, pal.subtext);
    let naps = if page.asleep >= 60.0 { format!("and slept through {} of it", how_long(page.asleep)) } else { String::new() };
    ui.centre(X, y + 28.0, LEFT, 20.0, &naps, Font::Small, pal.subtext);

    ui.card(RX, top, RW, h);
    out_for(ui, page, top + 16.0, &format!("{} has been out for", sheet.name));
    shares(ui, page, top + 84.0, i);
    let y = top + h + GAP;
    fortnight(ui, f, page, y);
    counts(ui, page, y + 116.0 + GAP)
}

/// Everyone's pages added up, and who's out the most.
fn everyone(ui: &mut Ui, f: &Facts, s: &State, top: f32) -> f32 {
    let pal = ui.pal;
    let mut all = Page::default();
    for p in f.stats.pets.values() {
        all.add(p);
    }
    let h = 318.0;
    ui.card(X, top, LEFT, h);
    ui.left(X + 18.0, top + 14.0, LEFT, 24.0, "Out the most", Font::Name, pal.text);
    let mut best: Vec<(usize, f64)> =
        f.stats.pets.iter().filter_map(|(id, p)| f.find(id).map(|i| (i, p.out))).filter(|(_, t)| *t >= 1.0).collect();
    best.sort_by(|a, b| b.1.total_cmp(&a.1));
    let most = best.first().map_or(1.0, |b| b.1);
    if best.is_empty() {
        ui.wrap(
            X + 18.0,
            top + 44.0,
            LEFT - 36.0,
            60.0,
            "Nobody yet. The first page gets written as soon as a pet has been out for a bit.",
            Font::Body,
            pal.subtext,
        );
    }
    for (n, &(i, secs)) in best.iter().take(4).enumerate() {
        let sheet = &f.sheets[i];
        let ry = top + 48.0 + n as f32 * 66.0;
        ui.hit(X + 8.0, ry - 3.0, LEFT - 16.0, 62.0, Hit::Face(i));
        let warm = ui.warm(Hit::Face(i));
        if warm > 0.0 {
            ui.fill(X + 8.0, ry - 3.0, LEFT - 16.0, 62.0, 12.0, mix(pal.surface, pal.text, warm * 0.04));
        }
        let colour = mix(pal.surface, body_colour(sheet), 0.32);
        ui.stage(frame(sheet.anim("idle"), s.t + n as f32), &sheet.palette, (X + 16.0, ry, 56.0, 56.0), colour, 2.0, 0.0);
        ui.left(X + 84.0, ry + 4.0, LEFT - 100.0, 20.0, &sheet.name, Font::Strong, pal.text);
        ui.left(X + 84.0, ry + 22.0, LEFT - 100.0, 18.0, &how_long(secs), Font::Small, pal.subtext);
        let w = LEFT - 104.0;
        let grow = ui.motion.from(("most", i), 0.0, (secs / most) as f32);
        ui.fill(X + 84.0, ry + 44.0, w, 5.0, 2.5, mix(pal.surface, pal.text, 0.08));
        ui.fill(X + 84.0, ry + 44.0, (w * grow).max(5.0), 5.0, 2.5, pal.accent);
    }

    ui.card(RX, top, RW, h);
    out_for(ui, &all, top + 16.0, "Put together, they've been out for");
    shares(ui, &all, top + 84.0, usize::MAX);
    let y = top + h + GAP;
    fortnight(ui, f, &all, y);
    counts(ui, &all, y + 116.0 + GAP)
}

fn out_for(ui: &mut Ui, page: &Page, y: f32, label: &str) {
    let pal = ui.pal;
    ui.left(RX + 20.0, y, RW - 40.0, 20.0, label, Font::Body, pal.subtext);
    ui.left(RX + 20.0, y + 20.0, RW - 40.0, 34.0, &how_long(page.out), Font::Title, pal.text);
}

/// What it joined in with, as one bar and a list under it.
fn shares(ui: &mut Ui, page: &Page, y: f32, who: usize) {
    let pal = ui.pal;
    let (x, w) = (RX + 20.0, RW - 40.0);
    let ranked = page.ranked();
    let empty = mix(pal.surface, pal.text, 0.07);
    ui.fill(x, y, w, 18.0, 9.0, empty);
    if ranked.is_empty() {
        let about = "What gets a pet going shows up here: music, videos, a game you're playing, or just you.";
        ui.wrap(x, y + 30.0, w, 44.0, about, Font::Body, pal.subtext);
        return;
    }
    // the bar fills from the left when the page opens
    let grown = ui.motion.from(("shares", who), 0.0, 1.0);
    let wide = (w * grown).max(18.0);
    let mut from = 0.0;
    for (n, (j, share)) in ranked.iter().enumerate() {
        let part = wide * *share as f32 / 100.0;
        let last = n + 1 == ranked.len();
        // each piece runs on under the next, so only the ends are round
        let to = if last { wide } else { from + part };
        let c = j.colour();
        if n == 0 {
            ui.fill(x, y, wide, 18.0, 9.0, c);
        } else {
            let left = x + from;
            let r: f32 = if last { 9.0 } else { 0.0 };
            ui.fill(left, y, x + wide - left, 18.0, r.min((x + wide - left) / 2.0), c);
            if last && x + wide - left > 9.0 {
                ui.fill(left, y, 9.0, 18.0, 0.0, c);
            }
            ui.fill(left, y, 2.0, 18.0, 0.0, pal.surface);
        }
        from = to;
    }
    let rows = ranked.len().min(6);
    for (n, (j, share)) in ranked.iter().take(rows).enumerate() {
        let ry = y + 32.0 + n as f32 * 30.0;
        ui.fill(x, ry + 9.0, 11.0, 11.0, 4.0, j.colour());
        // more than fit: the last row stands for the rest
        let (name, share) =
            if n == 5 && ranked.len() > 6 { ("Everything else", ranked[5..].iter().map(|r| r.1).sum()) } else { (j.title(), *share) };
        ui.left(x + 22.0, ry, 200.0, 28.0, name, Font::Body, pal.text);
        ui.right(x, ry, w, 28.0, &format!("{share}%"), Font::Name, pal.text);
        let secs = if n == 5 && ranked.len() > 6 { ranked[5..].iter().map(|r| page.spent(r.0)).sum() } else { page.spent(*j) };
        ui.right(x, ry, w - 52.0, 28.0, &how_long(secs), Font::Small, pal.subtext);
    }
}

/// A bar for each of the last fourteen days.
fn fortnight(ui: &mut Ui, f: &Facts, page: &Page, y: f32) {
    let pal = ui.pal;
    ui.card(X, y, CW, 116.0);
    ui.left(X + 20.0, y + 14.0, 200.0, 22.0, "The last two weeks", Font::Name, pal.text);
    let days = page.fortnight(f.today);
    let top = days.iter().copied().fold(0.0, f64::max);
    let total: f64 = days.iter().sum();
    let note = if total >= 60.0 { how_long(total) } else { "Quiet so far".into() };
    ui.left(X + 20.0, y + 38.0, 180.0, 20.0, &note, Font::Body, pal.subtext);
    let (x0, w) = (X + 212.0, CW - 232.0);
    let step = w / DAYS as f32;
    let tall = 58.0;
    for (n, &secs) in days.iter().enumerate() {
        let x = x0 + n as f32 * step + 5.0;
        let bw = step - 10.0;
        let share = if top > 0.0 { (secs / top) as f32 } else { 0.0 };
        let h = ui.motion.from(("day", n), 0.0, share) * tall;
        let today = n + 1 == DAYS;
        ui.fill(x, y + 16.0 + tall - 4.0, bw, 4.0, 2.0, mix(pal.surface, pal.text, 0.08));
        if h > 1.0 {
            let c = if today { pal.accent } else { mix(pal.surface, pal.accent, if pal.dark { 0.45 } else { 0.42 }) };
            ui.fill(x, y + 16.0 + tall - h.max(4.0), bw, h.max(4.0), (bw / 3.0).min(h / 2.0).max(2.0), c);
        }
        if today || n == 0 || n == 7 {
            let label = if today { "Today".into() } else { day_name(f.today.saturating_sub((DAYS - 1 - n) as u32)) };
            ui.centre(x - 20.0, y + 80.0, bw + 40.0, 20.0, &label, Font::Small, pal.subtext);
        }
    }
}

/// Beats, pats and treats.
fn counts(ui: &mut Ui, page: &Page, y: f32) -> f32 {
    let pal = ui.pal;
    let t = page.tally;
    let w = (CW - GAP * 2.0) / 3.0;
    let all = [
        ("note", t.beats, "steps danced", "step danced"),
        ("heart", t.pats, "pats from you", "pat from you"),
        ("cookie", t.treats, "treats eaten", "treat eaten"),
    ];
    for (n, (icon, many, label, single)) in all.into_iter().enumerate() {
        let x = X + n as f32 * (w + GAP);
        ui.card(x, y, w, 70.0);
        ui.fill(x + 14.0, y + 14.0, 42.0, 42.0, 13.0, mix(pal.surface, pal.accent, if pal.dark { 0.2 } else { 0.13 }));
        ui.icon_at(icon, x + 35.0, y + 35.0, 2.0, [pal.text, pal.accent, pal.surface], false);
        ui.left(x + 68.0, y + 12.0, w - 80.0, 26.0, &grouped(many as u64), Font::Number, pal.text);
        ui.left(x + 68.0, y + 37.0, w - 80.0, 18.0, if many == 1 { single } else { label }, Font::Small, pal.subtext);
    }
    y + 70.0
}

/// The switch, and a way to start over.
fn keep(ui: &mut Ui, f: &Facts, s: &State, y: f32) -> f32 {
    let who = s.diary.filter(|_| f.cfg.stats).map(|i| f.sheets[i].name.as_str());
    ui.card(X, y, CW, 124.0);
    ui.switch_row(
        X,
        y,
        CW,
        62.0,
        "Keep a diary",
        "It stays on this PC, in a small text file next to your settings",
        f.cfg.stats,
        Hit::KeepDiary,
    );
    ui.divider(X + 20.0, y + 62.0, CW - 40.0);
    let title = who.map_or("Start everyone's diary over".into(), |n| format!("Start {n}'s diary over"));
    let sure = s.sure > 0.0;
    ui.row_text(
        X + 20.0,
        y + 62.0,
        360.0,
        62.0,
        &title,
        if sure { "There's no getting it back" } else { "A clean page. Hearts and looks stay as they are" },
    );
    if sure {
        let w = 150.0;
        ui.button(X + CW - 20.0 - w, y + 76.0, w, "bin", "Yes, wipe it", Hit::ReallyStartOver, true);
    } else {
        let w = 112.0;
        ui.button(X + CW - 20.0 - w, y + 76.0, w, "undo", "Start over", Hit::StartOver, false);
    }
    y + 124.0
}
