//! Just enough semantic versioning to tell whether a release tag is newer
//! than the running build.

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct Version {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
    /// Pre-releases sort before the release they lead up to. We do not try to
    /// order two pre-releases against each other; one is as good as another.
    pub release: bool,
}

impl Version {
    pub fn parse(s: &str) -> Option<Version> {
        let s = s.trim().trim_start_matches(['v', 'V']);
        let (core, pre) = match s.split_once('-') {
            Some((c, p)) => (c, Some(p)),
            None => (s, None),
        };
        let core = core.split('+').next()?;
        let mut parts = core.split('.');
        let major = parts.next()?.parse().ok()?;
        let minor = parts.next().unwrap_or("0").parse().ok()?;
        let patch = parts.next().unwrap_or("0").parse().ok()?;
        if parts.next().is_some() {
            return None;
        }
        Some(Version { major, minor, patch, release: pre.is_none() })
    }
}

/// True when `tag` names a version newer than `running`.
pub fn is_newer(tag: &str, running: &str) -> bool {
    match (Version::parse(tag), Version::parse(running)) {
        (Some(t), Some(r)) => t > r,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses() {
        let v = Version::parse("v1.2.3").unwrap();
        assert_eq!((v.major, v.minor, v.patch, v.release), (1, 2, 3, true));
        assert!(!Version::parse("2.0.0-rc.1").unwrap().release);
        assert_eq!(Version::parse("1.4").unwrap().patch, 0);
        assert!(Version::parse("1.2.3.4").is_none());
        assert!(Version::parse("latest").is_none());
        assert!(Version::parse("").is_none());
    }

    #[test]
    fn compares() {
        assert!(is_newer("v1.0.1", "1.0.0"));
        assert!(is_newer("v1.1.0", "1.0.9"));
        assert!(is_newer("2.0.0", "1.99.99"));
        assert!(!is_newer("v1.0.0", "1.0.0"));
        assert!(!is_newer("v0.9.0", "1.0.0"));
        assert!(!is_newer("v1.1.0-beta.1", "1.1.0"));
        assert!(is_newer("v1.1.0", "1.1.0-beta.1"));
        assert!(!is_newer("garbage", "1.0.0"));
    }

    #[test]
    fn current_matches_cargo() {
        assert!(Version::parse(env!("CARGO_PKG_VERSION")).is_some());
    }
}
