//! What came with this version, and the page about the app itself.

use crate::looks::{Outfit, Wear};
use crate::raster::mix;
use crate::ui::kit::{body_colour, frame, Align, Font, Ui};
use crate::ui::{Again, Facts, Hit, State, Tab, UpdateState, CW, NEW_PETS, X};

/// Who shows each piece of news, and how.
struct News {
    pet: &'static str,
    anim: &'static str,
    wears: Option<(Outfit, usize, Wear, usize)>,
    title: &'static str,
    about: &'static str,
    more: Option<(Tab, &'static str)>,
}

const NEWS: [News; 10] = [
    News {
        pet: "gummy",
        anim: "dance",
        wears: None,
        title: "Right on the beat",
        about: "They hear the tempo now and step on it, not somewhere near it. Two or more dance in a row.",
        more: Some((Tab::Sound, "Music and sound")),
    },
    News {
        pet: "mochi",
        anim: "walk",
        wears: Some((Outfit::Beanie, 9, Wear::Jumper, 6)),
        title: "A proper wardrobe",
        about: "Coats, markings, eye colours, hats, clothes and things to carry. Mix whatever you like.",
        more: Some((Tab::DressUp, "Dress someone up")),
    },
    News {
        pet: "kai",
        anim: "own",
        wears: None,
        title: "Everyone has a party piece",
        about: "Kai spins in his shell. Nori slides past on his belly. Double-click a pet and see if it feels like it.",
        more: None,
    },
    News {
        pet: "sesame",
        anim: "love",
        wears: None,
        title: "One thing they can't resist",
        about: "Sesame lies down on the keyboard when you write. Mochi wants the box when a download lands.",
        more: Some((Tab::Computer, "Let them join in")),
    },
    News {
        pet: "clover",
        anim: "happy",
        wears: None,
        title: "Hugs, snacks and somersaults",
        about: "Press and hold for a hug. Hold the cursor over a head and it jumps. Give them a good throw.",
        more: Some((Tab::Habits, "How to")),
    },
    News {
        pet: "pip",
        anim: "happy",
        wears: Some((Outfit::Santa, 6, Wear::Scarf, 6)),
        title: "Seasons",
        about: "Snow that settles on your taskbar, spring flowers, summer fireflies and leaves to kick through.",
        more: Some((Tab::Seasons, "See them")),
    },
    News {
        pet: "olive",
        anim: "love",
        wears: None,
        title: "Everybody has a diary",
        about: "How long they've been out, what gets them going, and how many pats you've given them.",
        more: Some((Tab::Diary, "Read it")),
    },
    News {
        pet: "rio",
        anim: "talk",
        wears: None,
        title: "Voices and faces",
        about: "A squawk for the parrot, a ribbit for the frog. And eyes that follow your cursor about.",
        more: Some((Tab::Sound, "Turn them up")),
    },
    News {
        pet: "bolt",
        anim: "love",
        wears: None,
        title: "They notice more",
        about: "A low battery, a USB stick, the internet going down, a Recycle Bin that needs emptying.",
        more: Some((Tab::Computer, "Pick what")),
    },
    News {
        pet: "pickle",
        anim: "love",
        wears: None,
        title: "Company for more apps",
        about: "Films, anime, 3D, podcasts, sports, the weather. Pickle has opinions about films.",
        more: None,
    },
];

pub fn draw_news(ui: &mut Ui, f: &Facts, s: &mut State, top: f32, dt: f32, again: &mut Again) -> f32 {
    let pal = ui.pal;
    *again = Again::Often;
    // the new pets, out for a walk together
    let new: Vec<&str> = NEW_PETS.iter().copied().filter(|id| f.find(id).is_some()).collect();
    let h = 162.0;
    if ui.visible(top, h) {
        let k = ui.k;
        let cell = (3.0 * k).round().max(1.0);
        let (w, tall) = ((CW * k / cell).ceil() as i32, (h * k / cell).ceil() as i32);
        let out = f.outside();
        s.parade.follow(&new, f.plain, w as f32, &mut s.rng);
        s.parade.step(dt.min(0.05), w as f32, false, &mut s.rng);
        s.scene.paint(w, tall, &out, s.t, dt);
        s.parade.paint(&mut s.scene, f.plain);
        ui.shadow(X, top, CW, h, 18.0, 5.0);
        let clip = ui.clip_box(X, top, CW, h);
        ui.c.picture(&s.scene.low, X * k, top * k, CW * k, h * k, 18.0 * k, cell as i32, (clip[1], clip[3]));
    }
    let mut y = top + h + 14.0;
    let many = crate::ui::number(new.len());
    ui.left(X + 2.0, y, CW, 26.0, &format!("{many} new pets"), Font::Number, pal.text);
    let names: Vec<&str> = new.iter().filter_map(|id| f.find(id)).map(|i| f.plain[i].name.as_str()).collect();
    let tall = ui.paragraph(X + 2.0, y + 28.0, CW - 160.0, &format!("{}.", crate::ui::list_of(&names)), Font::Body, pal.subtext);
    ui.button(X + CW - 132.0, y + 6.0, 132.0, "paw", "Meet them", Hit::NewPets, true);
    y += 28.0 + tall + 20.0;

    let gap = 14.0;
    let (w, h) = ((CW - gap) / 2.0, 142.0);
    s.dress_news(f, || NEWS.iter().map(|n| (n.pet, n.wears)).collect());
    for (n, item) in NEWS.iter().enumerate() {
        let (x, ry) = (X + (n % 2) as f32 * (w + gap), y + (n / 2) as f32 * (h + gap));
        if !ui.visible(ry, h) {
            continue;
        }
        ui.card(x, ry, w, h);
        if let Some(sheet) = s.news.get(n) {
            let colour = mix(pal.surface, body_colour(sheet), if pal.dark { 0.26 } else { 0.28 });
            let anim = sheet.anim(crate::draw::pick(sheet, item.anim));
            ui.stage(frame(anim, s.t + n as f32 * 0.4), &sheet.palette, (x + 8.0, ry + 8.0, 92.0, h - 16.0), colour, 3.0, 0.0);
        }
        let tx = x + 114.0;
        let tw = w - 126.0;
        ui.left(tx, ry + 13.0, tw, 22.0, item.title, Font::Name, pal.text);
        ui.wrap(tx, ry + 37.0, tw, 74.0, item.about, Font::Small, pal.subtext);
        if let Some((tab, label)) = item.more {
            ui.link(tx, ry + h - 32.0, label, Hit::Tab(tab));
        }
    }
    y += NEWS.len().div_ceil(2) as f32 * (h + gap) + 4.0;
    ui.link(X + 2.0, y, "Every last change, on GitHub", Hit::Releases);
    y + 24.0
}

pub fn draw(ui: &mut Ui, f: &Facts, s: &State, top: f32) -> f32 {
    let pal = ui.pal;
    let h = 196.0;
    ui.card(X, top, CW, h);
    let mochi = &f.sheets[f.find("mochi").unwrap_or(0)];
    let colour = mix(pal.surface, body_colour(mochi), if pal.dark { 0.3 } else { 0.32 });
    let anim = if s.t % 9.0 > 7.6 { "wave" } else { "idle" };
    ui.stage(
        frame(mochi.anim(crate::draw::pick(mochi, anim)), s.t),
        &mochi.palette,
        (X + 8.0, top + 8.0, 196.0, h - 16.0),
        colour,
        6.0,
        0.0,
    );
    let x = X + 228.0;
    ui.left(x, top + 24.0, 400.0, 34.0, "Taskbar Companions", Font::Title, pal.text);
    ui.left(x, top + 58.0, 400.0, 20.0, &format!("Version {}", env!("CARGO_PKG_VERSION")), Font::Body, pal.subtext);
    let about = "Made by M.H. Afifi. It started with twelve pets on a taskbar and got a little out of hand. \
                 It's free, it's open source, and Mochi says hi.";
    ui.wrap(x, top + 84.0, CW - 252.0, 62.0, about, Font::Body, pal.text);
    let w = ui.link(x, top + 156.0, "The code", Hit::Repo);
    let w = w + ui.link(x + w + 22.0, top + 156.0, "Release notes", Hit::Releases) + 22.0;
    ui.link(x + w + 22.0, top + 156.0, "What's new", Hit::Tab(Tab::News));
    let mut y = top + h + 16.0;

    if f.store {
        ui.card(X, y, CW, 66.0);
        let sub = "New versions arrive by themselves. Your pets, their looks and the diary stay as they are.";
        ui.row_text(X + 20.0, y, CW - 40.0, 66.0, "Updates come from the Microsoft Store", sub);
        y += 66.0;
    } else {
        y = updates(ui, f, y);
    }
    y += 16.0;
    let text = "Everything the pets know stays on this PC: settings, looks and the diary. The only thing the app ever asks the internet is whether \
                there's a new version, and you can switch that off.";
    let text = if f.store {
        "Everything the pets know stays on this PC: settings, looks and the diary. There's no account and nothing is sent anywhere."
    } else {
        text
    };
    y = super::habits::note(ui, y, "lock", text) + 16.0;
    ui.centre(X, y, CW, 20.0, "MIT licence. The rounded letters are Fredoka, under the Open Font License.", Font::Small, pal.subtext);
    y + 20.0
}

fn updates(ui: &mut Ui, f: &Facts, y: f32) -> f32 {
    let row = 64.0;
    ui.card(X, y, CW, row * 2.0);
    let ver = |tag: &str| tag.trim_start_matches('v').to_string();
    let (title, sub) = match f.update {
        UpdateState::Available { tag, .. } => {
            (format!("Version {} is out", ver(tag)), "Your pets and settings stay as they are".to_string())
        }
        UpdateState::Downloading { tag, pct, .. } => (format!("Getting version {}", ver(tag)), format!("{pct}% so far")),
        UpdateState::Installing { tag } => (format!("Installing version {}", ver(tag)), "They'll be back in a moment".into()),
        UpdateState::DownloadFailed { tag, .. } => {
            (format!("Couldn't get version {}", ver(tag)), "Try again, or download it from the release page".into())
        }
        UpdateState::UpToDate => ("You've got the newest version".into(), "Checked just now".into()),
        UpdateState::Checking => ("Looking for a new version".into(), "Asking GitHub".into()),
        UpdateState::Failed => ("Couldn't check for a new version".into(), "GitHub didn't answer. Try again in a bit".into()),
        UpdateState::Idle => ("Updates".into(), "Haven't looked yet".into()),
    };
    ui.row_text(X + 20.0, y, 360.0, row, &title, &sub);
    let right = X + CW - 20.0;
    match f.update {
        UpdateState::Available { .. } => {
            ui.button(right - 130.0, y + 15.0, 130.0, "", "Update now", Hit::GetUpdate, true);
        }
        UpdateState::DownloadFailed { .. } => {
            ui.button(right - 256.0, y + 15.0, 126.0, "", "Release page", Hit::ReleasePage, false);
            ui.button(right - 118.0, y + 15.0, 118.0, "", "Try again", Hit::GetUpdate, true);
        }
        UpdateState::Downloading { pct, .. } => progress(ui, right - 180.0, y + 28.0, 180.0, *pct),
        UpdateState::Installing { .. } | UpdateState::Checking => {}
        _ => {
            ui.button(right - 118.0, y + 15.0, 118.0, "", "Check now", Hit::CheckNow, false);
        }
    }
    ui.divider(X + 20.0, y + row, CW - 40.0);
    ui.switch_row(
        X,
        y + row,
        CW,
        row,
        "Look for new versions",
        "Once a day, and when the app starts",
        f.cfg.check_updates,
        Hit::CheckUpdates,
    );
    y + row * 2.0
}

/// How much of a download has arrived.
pub fn progress(ui: &mut Ui, x: f32, y: f32, w: f32, pct: u8) {
    let pal = ui.pal;
    let p = ui.motion.to("download", pct.min(100) as f32 / 100.0);
    ui.fill(x, y, w, 8.0, 4.0, pal.track);
    ui.fill(x, y, (w * p).max(8.0), 8.0, 4.0, pal.accent);
}

/// For the first page, where there's no room for a card.
pub fn small_print(ui: &mut Ui, x: f32, y: f32, w: f32, text: &str) {
    let c = ui.pal.subtext;
    ui.text(x, y, w, 36.0, text, Font::Small, c, Align::Wrap);
}
