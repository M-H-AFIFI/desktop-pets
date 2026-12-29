//! What each pet has been up to: how long it's been out, what got it going
//! and how often you've said hello. Kept in `stats.ini` next to the settings,
//! on this computer only, and never sent anywhere.
//!
//! Everything here is counted while it happens. Nothing is guessed at
//! afterwards, and time the app was closed, paused or hidden doesn't count.

use std::collections::BTreeMap;

use crate::config::parse_ini;

/// The things a pet joins in with. Time spent pottering about on its own
/// isn't one of them.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Joined {
    Music,
    Videos,
    Coding,
    Games,
    Making,
    Work,
    Chats,
    Browsing,
    You,
}

impl Joined {
    pub const ALL: [Joined; 9] = [
        Joined::Music,
        Joined::Videos,
        Joined::Coding,
        Joined::Games,
        Joined::Making,
        Joined::Work,
        Joined::Chats,
        Joined::Browsing,
        Joined::You,
    ];

    fn key(self) -> &'static str {
        match self {
            Joined::Music => "music",
            Joined::Videos => "videos",
            Joined::Coding => "coding",
            Joined::Games => "games",
            Joined::Making => "making",
            Joined::Work => "work",
            Joined::Chats => "chats",
            Joined::Browsing => "browsing",
            Joined::You => "you",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Joined::Music => "Music",
            Joined::Videos => "Videos and anime",
            Joined::Coding => "Coding",
            Joined::Games => "Games",
            Joined::Making => "Making things",
            Joined::Work => "Work and study",
            Joined::Chats => "Chats and calls",
            Joined::Browsing => "Browsing",
            Joined::You => "You",
        }
    }

    /// Its colour on the stats page.
    pub fn colour(self) -> u32 {
        match self {
            Joined::Music => 0xffff_8a65,
            Joined::Videos => 0xfff2_6d8d,
            Joined::Coding => 0xff5b_8def,
            Joined::Games => 0xff8f_7be8,
            Joined::Making => 0xfff2_b84b,
            Joined::Work => 0xff4f_b49a,
            Joined::Chats => 0xff58_b8e0,
            Joined::Browsing => 0xffa3_b35a,
            Joined::You => 0xffe8_7bb8,
        }
    }

    fn index(self) -> usize {
        self as usize
    }
}

/// Little things that are counted rather than timed. The pet adds these up
/// and the app collects them.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Tally {
    pub beats: u32,
    pub pats: u32,
    pub treats: u32,
}

/// Days kept for the row of little bars.
pub const DAYS: usize = 14;

/// One pet's page. Times are in seconds.
#[derive(Clone, Default, PartialEq, Debug)]
pub struct Page {
    pub out: f64,
    pub asleep: f64,
    pub joined: [f64; Joined::ALL.len()],
    pub tally: Tally,
    /// Day number (days since 1970) and time out on it, newest last.
    pub days: Vec<(u32, f64)>,
    /// The first day it was out, counted.
    pub since: u32,
}

impl Page {
    /// All the time it spent joining in with something.
    pub fn joining(&self) -> f64 {
        self.joined.iter().sum()
    }

    pub fn spent(&self, on: Joined) -> f64 {
        self.joined[on.index()]
    }

    /// Adds another pet's page to this one.
    pub fn add(&mut self, other: &Page) {
        self.out += other.out;
        self.asleep += other.asleep;
        for (a, b) in self.joined.iter_mut().zip(other.joined) {
            *a += b;
        }
        self.tally.beats = self.tally.beats.saturating_add(other.tally.beats);
        self.tally.pats = self.tally.pats.saturating_add(other.tally.pats);
        self.tally.treats = self.tally.treats.saturating_add(other.tally.treats);
        // `fortnight` adds up days that are in here twice
        self.days.extend(&other.days);
        if self.since == 0 || (other.since > 0 && other.since < self.since) {
            self.since = other.since;
        }
    }

    /// Whole percentages of the time it joined in, which always add up to
    /// 100 (or all 0, before it has joined in with anything). Whatever is
    /// lost to rounding down goes to those that lost the most.
    pub fn percents(&self) -> [u32; Joined::ALL.len()] {
        let total = self.joining();
        let mut out = [0; Joined::ALL.len()];
        if total < 1.0 {
            return out;
        }
        let exact = self.joined.map(|s| s / total * 100.0);
        for (o, e) in out.iter_mut().zip(exact) {
            *o = e.floor() as u32;
        }
        let mut short: Vec<usize> = (0..out.len()).filter(|&i| exact[i] > 0.0).collect();
        short.sort_by(|&a, &b| exact[b].fract().total_cmp(&exact[a].fract()));
        let missing = 100 - out.iter().sum::<u32>();
        for &i in short.iter().cycle().take(missing as usize) {
            out[i] += 1;
        }
        out
    }

    /// What it joined in with, most first, with its share.
    pub fn ranked(&self) -> Vec<(Joined, u32)> {
        let shares = self.percents();
        let mut all: Vec<(Joined, u32)> = Joined::ALL.into_iter().map(|j| (j, shares[j.index()])).filter(|(_, p)| *p > 0).collect();
        all.sort_by(|a, b| b.1.cmp(&a.1).then(self.joined[b.0.index()].total_cmp(&self.joined[a.0.index()])));
        all
    }

    /// How well you two know each other, by how long it's been out.
    pub fn friendship(&self) -> &'static str {
        match (self.out / 3600.0) as u32 {
            0 => "Just moved in",
            1..=9 => "Settling in",
            10..=49 => "One of the family",
            50..=199 => "Old friend",
            _ => "Part of the furniture",
        }
    }

    /// A line about it, going by what it likes best.
    pub fn verdict(&self) -> &'static str {
        if self.joining() < 60.0 {
            return "Nothing to report yet. Put some music on?";
        }
        match self.ranked().first() {
            Some((Joined::Music, _)) => "Mostly here for the music.",
            Some((Joined::Videos, _)) => "Never misses an episode.",
            Some((Joined::Coding, _)) => "Has seen every one of your bugs.",
            Some((Joined::Games, _)) => "Your player two.",
            Some((Joined::Making, _)) => "Likes watching you make things.",
            Some((Joined::Work, _)) => "Reads over your shoulder.",
            Some((Joined::Chats, _)) => "Knows all the gossip.",
            Some((Joined::Browsing, _)) => "Loves a bit of window shopping.",
            Some((Joined::You, _)) => "Likes you best of all.",
            None => "Taking it all in.",
        }
    }

    /// Time out on each of the last `DAYS` days up to `today`, oldest first.
    pub fn fortnight(&self, today: u32) -> [f64; DAYS] {
        let mut out = [0.0; DAYS];
        for &(day, secs) in &self.days {
            let ago = today.wrapping_sub(day) as usize;
            if ago < DAYS {
                out[DAYS - 1 - ago] += secs;
            }
        }
        out
    }
}

/// Every pet's page.
#[derive(Clone, Default, PartialEq, Debug)]
pub struct Stats {
    pub pets: BTreeMap<String, Page>,
    /// Something was counted since the last save.
    pub unsaved: bool,
}

impl Stats {
    /// Counts `dt` seconds of a pet being out, on day `today`.
    pub fn count(&mut self, id: &str, dt: f64, joined: Option<Joined>, asleep: bool, tally: Tally, today: u32) {
        if !(dt > 0.0 && dt < 60.0) {
            return;
        }
        if !self.pets.contains_key(id) {
            self.pets.insert(id.to_string(), Page { since: today, ..Page::default() });
        }
        let Some(p) = self.pets.get_mut(id) else { return };
        self.unsaved = true;
        p.out += dt;
        if asleep {
            p.asleep += dt;
        }
        if let Some(j) = joined {
            p.joined[j.index()] += dt;
        }
        p.tally.beats = p.tally.beats.saturating_add(tally.beats);
        p.tally.pats = p.tally.pats.saturating_add(tally.pats);
        p.tally.treats = p.tally.treats.saturating_add(tally.treats);
        match p.days.last_mut() {
            Some((day, secs)) if *day == today => *secs += dt,
            _ => {
                p.days.push((today, dt));
                if p.days.len() > DAYS {
                    p.days.remove(0);
                }
            }
        }
    }

    /// Starts one pet's page over.
    pub fn forget(&mut self, id: &str) {
        self.unsaved |= self.pets.remove(id).is_some();
    }

    pub fn forget_all(&mut self) {
        self.unsaved |= !self.pets.is_empty();
        self.pets.clear();
    }

    pub fn parse(text: &str) -> Stats {
        let mut s = Stats::default();
        for (k, v) in parse_ini(text) {
            let Some((what, id)) = k.split_once('.') else { continue };
            if id.is_empty() {
                continue;
            }
            let p = s.pets.entry(id.to_string()).or_default();
            let secs = v.parse::<f64>().ok().filter(|n| n.is_finite() && *n >= 0.0);
            let whole = v.parse::<u32>().unwrap_or(0);
            match what {
                "out" => p.out = secs.unwrap_or(0.0),
                "asleep" => p.asleep = secs.unwrap_or(0.0),
                "beats" => p.tally.beats = whole,
                "pats" => p.tally.pats = whole,
                "treats" => p.tally.treats = whole,
                "since" => p.since = whole,
                "days" => {
                    for d in v.split_whitespace() {
                        if let Some((Ok(day), Ok(secs))) = d.split_once(':').map(|(d, s)| (d.parse::<u32>(), s.parse::<u32>())) {
                            p.days.push((day, secs as f64));
                        }
                    }
                    p.days.sort_by_key(|d| d.0);
                    let extra = p.days.len().saturating_sub(DAYS);
                    p.days.drain(..extra);
                }
                _ => {
                    if let Some(j) = Joined::ALL.into_iter().find(|j| j.key() == what) {
                        p.joined[j.index()] = secs.unwrap_or(0.0);
                    }
                }
            }
        }
        // a hand-edited file can't make a pet join in for longer than it was out
        for p in s.pets.values_mut() {
            p.out = p.out.max(p.joining()).max(p.asleep);
        }
        s
    }

    pub fn to_text(&self) -> String {
        let mut out = String::from("# What the pets have been up to, in seconds. This never leaves your computer.\n");
        let mut line = |what: &str, id: &str, v: String| {
            if v != "0" {
                out.push_str(&format!("{what}.{id} = {v}\n"));
            }
        };
        for (id, p) in &self.pets {
            line("out", id, format!("{:.0}", p.out));
            line("asleep", id, format!("{:.0}", p.asleep));
            for j in Joined::ALL {
                line(j.key(), id, format!("{:.0}", p.joined[j.index()]));
            }
            line("beats", id, p.tally.beats.to_string());
            line("pats", id, p.tally.pats.to_string());
            line("treats", id, p.tally.treats.to_string());
            line("since", id, p.since.to_string());
            if !p.days.is_empty() {
                line("days", id, p.days.iter().map(|(d, s)| format!("{d}:{s:.0}")).collect::<Vec<_>>().join(" "));
            }
        }
        out
    }
}

/// `3 h 20 min`, `45 min`, `under a minute`.
pub fn how_long(secs: f64) -> String {
    let min = (secs / 60.0) as u64;
    match (min / 60, min % 60) {
        (0, 0) => "under a minute".into(),
        (0, m) => format!("{m} min"),
        (h, 0) => format!("{h} h"),
        (h, m) if h < 100 => format!("{h} h {m} min"),
        (h, _) => format!("{} h", grouped(h)),
    }
}

/// `12,480`
pub fn grouped(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// Days since 1 January 1970 for a date on the calendar.
pub fn day_number(year: u16, month: u16, day: u16) -> u32 {
    let (y, m, d) = (year as i64 - (month <= 2) as i64, month as i64, day as i64);
    let era = y.div_euclid(400);
    let of_era = y - era * 400;
    let of_year = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
    let of_era_days = of_era * 365 + of_era / 4 - of_era / 100 + of_year;
    (era * 146_097 + of_era_days - 719_468).max(0) as u32
}

/// `29 Dec`, from a day number.
pub fn day_name(day: u32) -> String {
    const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    let z = day as i64 + 719_468;
    let of_era = z.rem_euclid(146_097);
    let year_of_era = (of_era - of_era / 1460 + of_era / 36_524 - of_era / 146_096) / 365;
    let of_year = of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let m = (5 * of_year + 2) / 153;
    let d = of_year - (153 * m + 2) / 5 + 1;
    format!("{d} {}", MONTHS[((m + 2) % 12) as usize])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn busy() -> Stats {
        let mut s = Stats::default();
        for i in 0..1000 {
            let j = match i % 7 {
                0..=2 => Some(Joined::Music),
                3 => Some(Joined::Videos),
                4 => Some(Joined::Coding),
                _ => None,
            };
            s.count("mochi", 1.0, j, i % 7 == 6, Tally { beats: 2, ..Tally::default() }, 20_000 + i / 100);
        }
        s
    }

    #[test]
    fn percentages_always_add_up_to_a_hundred() {
        let p = &busy().pets["mochi"];
        assert_eq!(p.percents().iter().sum::<u32>(), 100);
        assert_eq!(p.ranked()[0], (Joined::Music, 60));
        // thirds are the classic way to end up with 99
        let thirds = Page { joined: [10.0, 10.0, 10.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], ..Page::default() };
        assert_eq!(thirds.percents(), [34, 33, 33, 0, 0, 0, 0, 0, 0]);
        // a sliver of one thing doesn't take a point from nothing
        for n in 1..60 {
            let mut p = Page::default();
            for (i, j) in p.joined.iter_mut().enumerate() {
                *j = ((n * (i + 3) * 37) % 101) as f64;
            }
            assert_eq!(p.percents().iter().sum::<u32>(), 100);
            for (share, secs) in p.percents().iter().zip(p.joined) {
                assert!(*share == 0 || secs > 0.0);
            }
        }
        assert_eq!(Page::default().percents().iter().sum::<u32>(), 0);
    }

    #[test]
    fn time_out_covers_everything_else() {
        let p = &busy().pets["mochi"];
        assert_eq!(p.out, 1000.0);
        assert!(p.joining() + p.asleep <= p.out);
        assert_eq!(p.days.iter().map(|d| d.1).sum::<f64>(), 1000.0);
        assert_eq!(p.tally.beats, 2000);
    }

    #[test]
    fn only_a_fortnight_of_days_is_kept() {
        let mut s = Stats::default();
        for day in 0..40 {
            s.count("pip", 30.0, None, false, Tally::default(), 20_000 + day);
        }
        let p = &s.pets["pip"];
        assert_eq!(p.days.len(), DAYS);
        assert_eq!(p.since, 20_000);
        let f = p.fortnight(20_039);
        assert!(f.iter().all(|&d| d == 30.0));
        // after a week away the bars have moved along
        let later = p.fortnight(20_046);
        assert_eq!(later.iter().filter(|&&d| d > 0.0).count(), 7);
        assert_eq!(later[DAYS - 1], 0.0);
    }

    #[test]
    fn saves_and_loads() {
        let mut s = busy();
        s.count("yuzu", 5.0, Some(Joined::You), false, Tally { pats: 3, treats: 1, beats: 0 }, 20_010);
        let back = Stats::parse(&s.to_text());
        for (id, p) in &s.pets {
            assert_eq!(back.pets[id].percents(), p.percents(), "{id}");
            assert_eq!(back.pets[id].tally, p.tally);
            assert_eq!(back.pets[id].since, p.since);
            assert!((back.pets[id].out - p.out).abs() < 1.0);
        }
        assert!(!back.unsaved);
    }

    #[test]
    fn rubbish_in_the_file_is_ignored() {
        let s = Stats::parse("out.mochi = lots\nmusic.mochi = -4\ndays.mochi = 5:x 20000:60 oops\nbeats.mochi = 1e9\n.mochi = 4\nout. = 5\nvideos.mochi = 90");
        let p = &s.pets["mochi"];
        assert_eq!(p.days, vec![(20_000, 60.0)]);
        assert_eq!(p.out, 90.0, "it can't have watched longer than it was out");
        assert_eq!(s.pets.len(), 1);
    }

    #[test]
    fn odd_steps_dont_count() {
        let mut s = Stats::default();
        s.count("mochi", f64::NAN, None, false, Tally::default(), 1);
        s.count("mochi", -3.0, None, false, Tally::default(), 1);
        s.count("mochi", 9999.0, None, false, Tally::default(), 1);
        assert!(s.pets.is_empty());
    }

    #[test]
    fn a_page_can_be_started_over() {
        let mut s = busy();
        s.unsaved = false;
        s.forget("nobody");
        assert!(!s.unsaved);
        s.forget("mochi");
        assert!(s.unsaved && s.pets.is_empty());
    }

    #[test]
    fn words_for_times() {
        assert_eq!(how_long(20.0), "under a minute");
        assert_eq!(how_long(60.0 * 45.0), "45 min");
        assert_eq!(how_long(3600.0 * 3.0 + 60.0 * 20.0), "3 h 20 min");
        assert_eq!(how_long(3600.0 * 5.0), "5 h");
        assert_eq!(how_long(3600.0 * 1234.5), "1,234 h");
        assert_eq!(grouped(1_234_567), "1,234,567");
    }

    #[test]
    fn days_on_the_calendar() {
        assert_eq!(day_number(1970, 1, 1), 0);
        assert_eq!(day_number(2000, 3, 1), 11_017);
        assert_eq!(day_number(2026, 12, 29), 20_816);
        assert_eq!(day_name(20_816), "29 Dec");
        assert_eq!(day_name(day_number(2028, 2, 29)), "29 Feb");
        assert_eq!(day_name(day_number(2027, 1, 1)), "1 Jan");
    }
}
