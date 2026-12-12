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

/// A release tag that is safe to put in a download address: "v" and three
/// numbers, nothing else.
pub fn plain_tag(tag: &str) -> bool {
    let Some(rest) = tag.strip_prefix('v') else { return false };
    let parts: Vec<&str> = rest.split('.').collect();
    parts.len() == 3 && parts.iter().all(|p| !p.is_empty() && p.len() <= 5 && p.bytes().all(|c| c.is_ascii_digit()))
}

/// True when the release GitHub describes in `json` already has `file` and
/// its checksum. A release that's still building, or one whose build broke,
/// has neither, and offering it would only end in a failed download.
pub fn has_download(json: &str, tag: &str, file: &str) -> bool {
    let listed = |name: &str| json.contains(&format!("/releases/download/{tag}/{name}\""));
    listed(file) && listed(&format!("{file}.sha256"))
}

/// The tag of the running build, for when the newest release can't be
/// installed yet and there's nothing newer to offer.
pub fn running_tag() -> String {
    format!("v{}", env!("CARGO_PKG_VERSION"))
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
    fn a_release_without_its_download_is_not_offered() {
        let url = "https://github.com/M-H-AFIFI/desktop-pets/releases/download/v1.5.0";
        let full = format!(
            r#"{{"tag_name":"v1.5.0","assets":[{{"browser_download_url":"{url}/a-setup.exe"}},{{"browser_download_url": "{url}/a-setup.exe.sha256"}}]}}"#
        );
        assert!(has_download(&full, "v1.5.0", "a-setup.exe"));
        let no_sum = format!(r#"{{"assets":[{{"browser_download_url":"{url}/a-setup.exe"}}]}}"#);
        assert!(!has_download(&no_sum, "v1.5.0", "a-setup.exe"));
        assert!(!has_download(r#"{"tag_name":"v1.5.0","assets":[]}"#, "v1.5.0", "a-setup.exe"));
        assert!(!has_download(&full, "v1.5.0", "a-setup"));
        assert!(running_tag().starts_with('v'));
    }

    #[test]
    fn current_matches_cargo() {
        assert!(Version::parse(env!("CARGO_PKG_VERSION")).is_some());
    }

    #[test]
    fn plain_tags_only() {
        assert!(plain_tag("v1.2.0"));
        assert!(plain_tag("v10.0.12"));
        assert!(!plain_tag("1.2.0"));
        assert!(!plain_tag("v1.2"));
        assert!(!plain_tag("v1.2.0-rc.1"));
        assert!(!plain_tag("v1.2.0/../../x"));
        assert!(!plain_tag("v1..0"));
    }
}
