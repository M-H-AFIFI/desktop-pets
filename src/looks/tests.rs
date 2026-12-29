use super::colour::to_hsl;
use super::spot::bounds;
use super::*;
use crate::raster::Canvas;
use crate::sprite::{self, load_built_in};

fn wardrobe() -> Wardrobe {
    Wardrobe::load()
}

fn pet(id: &str) -> Sheet {
    load_built_in().into_iter().find(|s| s.id == id).unwrap()
}

#[test]
fn drawn_coats_answer_to_underscores() {
    let comet = pet("comet");
    assert!(find_coat(&comet, "snow_leopard").is_some());
    assert!(find_coat(&comet, "Snow leopard").is_some());
    assert!(find_coat(&comet, "tiger").is_none());
}

#[test]
fn a_plain_look_changes_nothing() {
    let w = wardrobe();
    for s in &load_built_in() {
        // Yuzu brings her lantern along even when you've picked nothing
        let look = Look { carry: Some(Carried::default()), ..Look::default() };
        let d = dress(s, &look, &w);
        assert_eq!(d.palette, s.palette);
        assert_eq!(d.name, s.name);
        assert_eq!(d.size(), s.size());
        for (name, anim) in s.anims() {
            for (a, b) in anim.frames.iter().zip(&d.anim(name).frames) {
                assert_eq!(a.px, b.px, "{} {name}", s.id);
            }
        }
        assert!(d.dark.is_empty());
    }
}

#[test]
fn every_pet_says_what_its_body_is() {
    for s in &load_built_in() {
        assert!(!s.body.is_empty(), "{} has no body colours", s.id);
        assert!(s.eye.is_some(), "{} has no eye colour", s.id);
        assert!(s.face.is_some(), "{} doesn't say where its face is", s.id);
    }
}

#[test]
fn every_pet_can_look_around_and_speak_up() {
    for s in &load_built_in() {
        assert_eq!(s.anim("glance").frames.len(), 5, "{}: two to each side and one up", s.id);
        assert_eq!(s.anim("talk").frames.len(), 2, "{}: open and shut", s.id);
        let still = &s.anim("idle").frames[0].px;
        assert_eq!(&s.anim("talk").frames[1].px, still, "{}", s.id);
        for (n, f) in s.anim("glance").frames.iter().enumerate() {
            assert_ne!(&f.px, still, "{} doesn't move for glance {n}", s.id);
        }
        assert_ne!(&s.anim("talk").frames[0].px, still, "{} keeps its mouth shut", s.id);
    }
}

#[test]
fn a_new_coat_leaves_no_old_colours_behind() {
    let w = wardrobe();
    for s in &load_built_in() {
        for coat in &s.coats {
            let d = dress(s, &Look { coat: coat.name.clone(), ..Look::default() }, &w);
            for &i in &s.body {
                let (old, new) = (s.palette[i as usize], d.palette[i as usize]);
                assert_ne!(old, new, "{} keeps some of its old fur in {}", s.id, coat.name);
            }
        }
    }
}

#[test]
fn a_white_wolf_and_a_green_parrot() {
    let w = wardrobe();
    let onyx = pet("onyx");
    let snow = dress(&onyx, &Look { coat: "snow".into(), ..Look::default() }, &w);
    let main = snow.palette[snow.body[0] as usize];
    assert!(to_hsl(main).2 > 0.85, "a white wolf should be white");
    assert_eq!(snow.palette[snow.eye.unwrap() as usize], onyx.palette[onyx.eye.unwrap() as usize], "eyes stay the same");

    let lime = dress(&pet("rio"), &Look { coat: "Lime".into(), ..Look::default() }, &w);
    let (r, g, b) = {
        let c = lime.palette[lime.body[0] as usize];
        ((c >> 16) & 0xff, (c >> 8) & 0xff, c & 0xff)
    };
    assert!(g > r && g > b, "should be green");
}

/// Every frame of `d` is one size and only uses colours it has.
fn sound(d: &Sheet, what: &str) {
    let (w, h) = d.size();
    for f in d.frames().chain(d.dark.values().flat_map(|a| a.frames.iter())) {
        assert_eq!((f.w, f.h), (w, h), "{} {what}", d.id);
        assert!(f.px.iter().all(|&i| (i as usize) < d.palette.len()), "{} {what}", d.id);
    }
}

#[test]
fn any_pet_takes_any_coat_and_pattern() {
    let w = wardrobe();
    for s in &load_built_in() {
        for (i, (name, _)) in SWATCHES.iter().enumerate() {
            let look = Look { coat: name.to_string(), tummy: Some(i), cheeks: Some(i), ..Look::default() };
            let d = dress(s, &look, &w);
            // the outline doesn't change
            assert_eq!(d.palette[1], s.palette[1], "{} {name}", s.id);
        }
        for &pattern in Pattern::ALL {
            sound(&dress(s, &Look { pattern, ..Look::default() }, &w), pattern.key());
        }
    }
}

#[test]
fn every_hat_and_eye_fits_everyone() {
    let w = wardrobe();
    for s in &load_built_in() {
        for (i, &outfit) in Outfit::ALL.iter().enumerate() {
            let (face, gaze) = (Face::ALL[i % Face::ALL.len()], Gaze::ALL[i % Gaze::ALL.len()]);
            let look = Look { outfit, face, gaze, eyes: [Some(9), None], ..Look::default() };
            sound(&dress(s, &look, &w), outfit.key());
        }
    }
}

#[test]
fn all_clothes_and_things_fit_everyone() {
    let w = wardrobe();
    for s in &load_built_in() {
        for (i, &wear) in Wear::ALL.iter().enumerate() {
            sound(&dress(s, &Look { wear, outfit: Outfit::ALL[i], ..Look::default() }, &w), wear.key());
        }
        for (i, &item) in Item::ALL.iter().enumerate() {
            let carry = Some(Carried { item, shape: Shape::ALL[i % 6], night: i % 2 == 0, ..Carried::default() });
            let d = dress(s, &Look { carry, wear: Wear::ALL[i], outfit: Outfit::ALL[i + 5], ..Look::default() }, &w);
            sound(&d, item.key());
            assert_eq!(d.body_size().0, s.size().0, "{} stands where it did", s.id);
        }
    }
    let mochi = pet("mochi");
    for &shape in Shape::ALL {
        let carry = Some(Carried { item: Item::Lantern, shape, ..Carried::default() });
        sound(&dress(&mochi, &Look { carry, ..Look::default() }, &w), shape.key());
    }
}

#[test]
fn a_hat_goes_on_top() {
    let d = dress(&pet("mochi"), &Look { outfit: Outfit::Crown, ..Look::default() }, &wardrobe());
    let f = &d.anim("idle").frames[0];
    let (top, _, _) = bounds(f).unwrap();
    // the crown's gold shows in the top row
    let gold = d.palette.iter().position(|&c| c == 0xffffd65c).unwrap() as u8;
    assert!((0..f.w).any(|x| f.px[top * f.w + x] == gold || f.px[(top + 1) * f.w + x] == gold));
}

#[test]
fn own_things_change_colour_and_come_off() {
    let w = wardrobe();
    let mut seen = 0;
    for s in &load_built_in() {
        for t in &s.things {
            seen += 1;
            let look = Look { things: BTreeMap::from([(t.key.clone(), Some(9))]), ..Look::default() };
            let d = dress(s, &look, &w);
            assert_ne!(d.palette[t.colours[0] as usize], s.palette[t.colours[0] as usize], "{} {}", s.id, t.key);
            if !t.bare.is_empty() {
                let look = Look { things: BTreeMap::from([(t.key.clone(), None)]), ..Look::default() };
                let d = dress(s, &look, &w);
                assert!(d.frames().all(|f| f.px.iter().all(|p| !t.colours.contains(p))), "{} still has its {}", s.id, t.key);
            }
        }
    }
    assert!(seen > 20, "only {seen}");
}

#[test]
fn a_night_lantern_stays_in_by_day() {
    let yuzu = pet("yuzu");
    let d = dress(&yuzu, &Look::default(), &wardrobe());
    let glow = d.glow.expect("she carries a lantern of her own");
    let lit = |a: &crate::sprite::Anim| a.frames.iter().any(|f| f.px.contains(&glow));
    assert!(!lit(d.anim_at("idle", false)));
    assert!(lit(d.anim_at("idle", true)));
    let out = Look { carry: Carried::parse("lantern heart rose"), ..Look::default() };
    assert!(lit(dress(&yuzu, &out, &wardrobe()).anim_at("idle", false)));
}

#[test]
fn carried_things_round_trip() {
    for t in ["lantern star cherry honey night", "nothing", "balloon sky", "umbrella lilac night"] {
        assert_eq!(Carried::parse(t).unwrap().to_text().to_lowercase(), t);
    }
    assert!(Carried::parse("sword").is_none());
    assert!(Carried::parse("").is_none());
}

#[test]
fn the_season_never_replaces_what_you_picked() {
    let mine = Look { outfit: Outfit::Crown, wear: Wear::Robe, face: Face::Monocle, ..Look::default() };
    for season in Season::ALL {
        for n in 0..12 {
            assert_eq!(mine.in_season(season, n, &pet("mochi")), mine);
        }
    }
    assert!((0..5).any(|n| Look::default().in_season(Season::Winter, n, &pet("mochi")) != Look::default()));
    // Pickle has a jumper of his own
    assert!((0..5).all(|n| Look::default().in_season(Season::Winter, n, &pet("pickle")).wear == Wear::None));
}

#[test]
fn names_are_kept_tidy() {
    assert_eq!(tidy_name("  Snowy\n"), "Snowy");
    assert_eq!(tidy_name("A really very long name indeed"), "A really very ");
    assert_eq!(tidy_name("\u{7}"), "");
    let d = dress(&pet("bao"), &Look { name: "Biscotti".into(), ..Look::default() }, &wardrobe());
    assert_eq!(d.name, "Biscotti");
}

#[test]
fn the_wardrobe_has_everything_on_the_lists() {
    let keys = |src: &str| -> Vec<char> { src.lines().filter_map(|l| l.strip_prefix("color ")).filter_map(|l| l.chars().next()).collect() };
    assert_eq!(keys(sprite::OUTFITS)[1..3], ['A', 'a']);
    assert_eq!(keys(sprite::CARRY)[1..4], ['H', 'A', 'a']);
    let w = wardrobe();
    for o in Outfit::ALL.iter().filter(|&&o| o != Outfit::None && o != Outfit::Headphones) {
        assert!(w.hats.has(o.key()), "outfits.pet has no {}", o.key());
    }
    for i in Item::ALL.iter().filter(|&&i| i != Item::None && i != Item::Lantern) {
        assert!(w.carry.has(i.key()), "carry.pet has no {}", i.key());
    }
    for s in Shape::ALL {
        assert!(w.carry.has(&format!("lantern-{}", s.key())), "carry.pet has no {} lantern", s.key());
    }
}

#[test]
fn no_coat_is_offered_twice() {
    for pet in sprite::load_built_in() {
        let mut names: Vec<String> = coats(&pet).iter().map(|c| c.to_lowercase()).collect();
        names.sort();
        let all = names.len();
        names.dedup();
        assert_eq!(names.len(), all, "{} has two coats of the same name", pet.id);
    }
}

#[test]
fn keys_round_trip() {
    for &p in Pattern::ALL {
        assert_eq!(Pattern::from_key(p.key()), Some(p));
    }
    for &o in Outfit::ALL {
        assert_eq!(Outfit::from_key(o.key()), Some(o));
    }
    for &w in Wear::ALL {
        assert_eq!(Wear::from_key(w.key()), Some(w));
    }
}

/// Draws everyone in everything, to look at by eye:
/// `OUT=/tmp/sheets cargo test contact_sheets -- --ignored`
/// PETS=mochi,rio picks who, ONLY=hats what, and CLEAR=1 leaves out the
/// background.
#[test]
#[ignore = "writes pictures, for looking at"]
fn contact_sheets() {
    let out = std::path::PathBuf::from(std::env::var("OUT").expect("set OUT to a folder"));
    std::fs::create_dir_all(&out).unwrap();
    let (w, pets) = (wardrobe(), load_built_in());
    let zoom: i32 = std::env::var("ZOOM").ok().and_then(|z| z.parse().ok()).unwrap_or(3);
    let only = std::env::var("PETS").ok();
    let pets: Vec<&Sheet> = pets.iter().filter(|s| only.as_ref().is_none_or(|o| o.split(',').any(|p| p == s.id))).collect();

    // one row per pet, one column per look
    let grid = |name: &str, looks: Vec<Look>, anims: &[&str], night: bool| {
        if std::env::var("ONLY").is_ok_and(|o| !o.split(',').any(|n| name.starts_with(n))) {
            return;
        }
        let (cw, ch) = (36 * zoom, 34 * zoom);
        let cols = looks.len() * anims.len();
        let mut c = Canvas::new(cw * cols as i32, ch * pets.len() as i32);
        if std::env::var("CLEAR").is_err() {
            c.clear(if night { 0xff2b_2a3d } else { 0xffcf_dbe6 });
        }
        for (row, s) in pets.iter().enumerate() {
            for (i, look) in looks.iter().enumerate() {
                let d = dress(s, look, &w);
                for (j, anim) in anims.iter().enumerate() {
                    // `walk:1` is the second frame of walking
                    let (anim, n) = anim.split_once(':').map_or((*anim, 0), |(a, n)| (a, n.parse().unwrap()));
                    let a = d.anim_at(anim, night);
                    let f = &a.frames[n % a.frames.len()];
                    let x = cw * (i * anims.len() + j) as i32 + (cw - f.w as i32 * zoom) / 2;
                    let y = ch * (row as i32 + 1) - 2 * zoom;
                    c.sprite(f, &d.palette, x as f32, y as f32, zoom as f32, 1.0, 1.0, false, 1.0);
                }
            }
        }
        c.save(&out.join(format!("{name}.pam")));
    };
    let base = Look::default;
    grid("patterns", Pattern::ALL.iter().map(|&pattern| Look { pattern, ..base() }).collect(), &["idle"], false);
    grid("hats", Outfit::ALL.iter().map(|&outfit| Look { outfit, ..base() }).collect(), &["idle"], false);
    grid("faces", Face::ALL.iter().map(|&face| Look { face, ..base() }).collect(), &["idle", "blink", "sleep"], false);
    grid("clothes", Wear::ALL.iter().map(|&wear| Look { wear, ..base() }).collect(), &["idle"], false);
    let moves = ["idle:1", "walk:0", "walk:1", "walk:2", "sleep", "happy:0", "happy:1", "drag", "work", "fidget:1", "fidget:2", "dance:1"];
    for &wear in Wear::ALL {
        grid(&format!("moves-{}", wear.key()), vec![Look { wear, ..base() }], &moves, false);
    }
    let carry = |item, shape| Look { carry: Some(Carried { item, shape, ..Carried::default() }), ..base() };
    grid("carry", Item::ALL.iter().map(|&i| carry(i, Shape::Round)).collect(), &["idle"], false);
    grid("carry-moves", vec![carry(Item::Balloon, Shape::Round), carry(Item::Lantern, Shape::Star)], &moves, false);
    let dressed = Look { outfit: Outfit::ALL[2], face: Face::ALL[1], wear: Wear::ALL[1], ..carry(Item::Balloon, Shape::Round) };
    let acts: Vec<String> = (0..13).map(|i| format!("own:{i}")).chain((0..7).map(|i| format!("love:{i}"))).collect();
    let acts: Vec<&str> = acts.iter().map(String::as_str).collect();
    grid("acts", vec![dressed], &acts, false);
    grid("lanterns", Shape::ALL.iter().map(|&s| carry(Item::Lantern, s)).collect(), &["idle", "walk:1"], true);
    let eyes = |a, b| Look { eyes: [a, b], ..base() };
    grid(
        "eyes",
        vec![
            base(),
            eyes(Some(9), Some(9)),
            eyes(Some(12), Some(12)),
            eyes(Some(2), Some(2)),
            eyes(Some(10), Some(2)),
            eyes(Some(6), Some(6)),
        ],
        &["idle", "happy", "blink"],
        false,
    );
    grid("gazes", Gaze::ALL.iter().map(|&gaze| Look { gaze, ..base() }).collect(), &["idle", "walk:1"], false);
    for season in Season::ALL {
        let n = if season == Season::Winter { 8 } else { 6 };
        grid(season.key(), (0..n).map(|n| base().in_season(season, n, &pet("mochi"))).collect(), &["idle"], false);
    }
}

/// Draws single pets on nothing, dressed the way a settings file says, for
/// posters and the like. `CAST` is `pet:animation:frame` or
/// `pet:animation:frame:season:number`, with commas in between:
/// `CAST=mochi:happy:0,rio:idle:1:winter:0 LOOKS=config.ini OUT=/tmp/cast
/// cargo test portraits -- --ignored`
#[test]
#[ignore = "writes pictures, for posters"]
fn portraits() {
    let out = std::path::PathBuf::from(std::env::var("OUT").expect("set OUT to a folder"));
    std::fs::create_dir_all(&out).unwrap();
    let ini = std::env::var("LOOKS").map(|f| std::fs::read_to_string(f).unwrap()).unwrap_or_default();
    let sheets = load_built_in();
    let ids: Vec<&str> = sheets.iter().map(|s| s.id.as_str()).collect();
    let (config, w) = (crate::config::Config::parse(&ini, &ids), wardrobe());
    for (i, line) in std::env::var("CAST").expect("set CAST to who's in it").split(',').enumerate() {
        let p: Vec<&str> = line.trim().split(':').collect();
        let sheet = sheets.iter().find(|s| s.id == p[0]).expect(p[0]);
        let mut look = config.look(p[0]);
        if let [_, _, _, season, n] = p[..] {
            let season = Season::ALL.into_iter().find(|s| s.key() == season).expect(season);
            look = look.in_season(season, n.parse().unwrap(), sheet);
        }
        let d = dress(sheet, &look, &w);
        let a = d.anim_at(p[1], p.get(3) == Some(&"winter"));
        let f = &a.frames[p[2].parse::<usize>().unwrap() % a.frames.len()];
        let mut c = Canvas::new(f.w as i32, f.h as i32);
        c.sprite(f, &d.palette, 0.0, f.h as f32, 1.0, 1.0, 1.0, false, 1.0);
        c.save(&out.join(format!("{i:02}-{}.pam", p[0])));
    }
}
