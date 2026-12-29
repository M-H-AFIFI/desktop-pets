//! What time of year it is, and which season the app is dressed up for.

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Season {
    Spring,
    Summer,
    Autumn,
    Winter,
}

impl Season {
    #[cfg(test)]
    pub const ALL: [Season; 4] = [Season::Spring, Season::Summer, Season::Autumn, Season::Winter];

    /// The season in month 1 to 12. South of the equator it's the other
    /// way round.
    pub fn of_month(month: u16, south: bool) -> Season {
        let month = if south { (month + 5) % 12 + 1 } else { month };
        match month {
            3..=5 => Season::Spring,
            6..=8 => Season::Summer,
            9..=11 => Season::Autumn,
            _ => Season::Winter,
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Season::Spring => "spring",
            Season::Summer => "summer",
            Season::Autumn => "autumn",
            Season::Winter => "winter",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Season::Spring => "Spring",
            Season::Summer => "Summer",
            Season::Autumn => "Autumn",
            Season::Winter => "Winter",
        }
    }
}

/// The seasons setting.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum Dressing {
    /// The app looks the same all year.
    #[default]
    Off,
    /// Changes with the calendar.
    Calendar,
    /// Always this one.
    Always(Season),
}

impl Dressing {
    pub const ALL: [Dressing; 6] = [
        Dressing::Off,
        Dressing::Calendar,
        Dressing::Always(Season::Spring),
        Dressing::Always(Season::Summer),
        Dressing::Always(Season::Autumn),
        Dressing::Always(Season::Winter),
    ];

    pub fn key(self) -> &'static str {
        match self {
            Dressing::Off => "off",
            Dressing::Calendar => "auto",
            Dressing::Always(s) => s.key(),
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Dressing::Off => "Off",
            Dressing::Calendar => "By the calendar",
            Dressing::Always(s) => s.title(),
        }
    }

    pub fn from_key(v: &str) -> Option<Dressing> {
        let v = v.trim().to_ascii_lowercase();
        let v = if v == "fall" { "autumn" } else { &v };
        Dressing::ALL.into_iter().find(|d| d.key() == v)
    }

    /// The season to dress up for right now, if any.
    pub fn season(self, month: u16, south: bool) -> Option<Season> {
        match self {
            Dressing::Off => None,
            Dressing::Calendar => Some(Season::of_month(month, south)),
            Dressing::Always(s) => Some(s),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_month_has_a_season_in_both_halves_of_the_world() {
        assert_eq!(Season::of_month(12, false), Season::Winter);
        assert_eq!(Season::of_month(2, false), Season::Winter);
        assert_eq!(Season::of_month(3, false), Season::Spring);
        assert_eq!(Season::of_month(7, false), Season::Summer);
        assert_eq!(Season::of_month(10, false), Season::Autumn);
        assert_eq!(Season::of_month(12, true), Season::Summer);
        assert_eq!(Season::of_month(1, true), Season::Summer);
        assert_eq!(Season::of_month(7, true), Season::Winter);
        assert_eq!(Season::of_month(4, true), Season::Autumn);
        assert_eq!(Season::of_month(9, true), Season::Spring);
    }

    #[test]
    fn settings_round_trip() {
        for d in Dressing::ALL {
            assert_eq!(Dressing::from_key(d.key()), Some(d));
        }
        assert_eq!(Dressing::from_key(" Fall "), Some(Dressing::Always(Season::Autumn)));
        assert_eq!(Dressing::from_key("monsoon"), None);
        assert_eq!(Dressing::Off.season(12, false), None);
        assert_eq!(Dressing::Calendar.season(12, false), Some(Season::Winter));
        assert_eq!(Dressing::Always(Season::Spring).season(12, false), Some(Season::Spring));
    }
}
