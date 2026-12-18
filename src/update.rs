//! Release versions and Windows x64 archive selection.

use std::fmt;

/// A release version as the release workflow tags it: `v` and three numbers.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Version {
    major: u32,
    minor: u32,
    patch: u32,
}

impl Version {
    /// Reads `1.2.3` or the tag `v1.2.3`. Anything else, such as a prerelease suffix, is not a
    /// release version.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let numbers = text
            .strip_prefix('v')
            .unwrap_or(text)
            .split('.')
            .map(|part| {
                (!part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit()))
                    .then(|| part.parse().ok())
                    .flatten()
            })
            .collect::<Option<Vec<u32>>>()?;
        match numbers[..] {
            [major, minor, patch] => Some(Self {
                major,
                minor,
                patch,
            }),
            _ => None,
        }
    }
}

impl fmt::Display for Version {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

/// One entry of the GitHub release list.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Release {
    pub tag: String,
    pub draft: bool,
    pub prerelease: bool,
    pub assets: Vec<Asset>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Asset {
    pub name: String,
    pub url: String,
}

/// A newer release and the address of its archive.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Update {
    pub version: Version,
    pub url: String,
}

/// The newest published Windows x64 release newer than `current`.
#[must_use]
pub fn newest_windows_update(current: Version, releases: &[Release]) -> Option<Update> {
    releases
        .iter()
        .filter(|release| !release.draft && !release.prerelease)
        .filter_map(|release| {
            let version = Version::parse(&release.tag)?;
            let name = format!("AltTabio-{version}-windows-x64.zip");
            let asset = release.assets.iter().find(|asset| asset.name == name)?;
            Some(Update {
                version,
                url: asset.url.clone(),
            })
        })
        .filter(|update| update.version > current)
        .max_by_key(|update| update.version)
}

/// What a look at the release list found.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Checked {
    UpToDate,
    Available(Update),
    /// A newer release exists, but this copy cannot replace itself, for the reason given.
    Blocked(Version, String),
}

#[cfg(test)]
mod tests {
    use super::*;

    fn version(text: &str) -> Version {
        Version::parse(text).unwrap_or_else(|| panic!("{text} is a version"))
    }

    fn release(tag: &str, assets: &[&str]) -> Release {
        Release {
            tag: tag.to_owned(),
            draft: false,
            prerelease: false,
            assets: assets
                .iter()
                .map(|name| Asset {
                    name: (*name).to_owned(),
                    url: format!("https://example.com/{name}"),
                })
                .collect(),
        }
    }

    fn update(text: &str) -> Update {
        Update {
            version: version(text),
            url: format!("https://example.com/AltTabio-{text}-windows-x64.zip"),
        }
    }

    #[test]
    fn versions_parse_from_tags_and_compare_by_number() {
        assert_eq!(version("v1.2.3"), version("1.2.3"));
        assert_eq!(version("v1.10.0").to_string(), "1.10.0");
        assert!(version("1.10.0") > version("1.9.9"));
        assert!(version("2.0.0") > version("1.99.99"));
        for text in [
            "",
            "v",
            "1.2",
            "1.2.3.4",
            "1.2.x",
            "1.2.3-beta",
            "1.+2.3",
            "1..3",
        ] {
            assert_eq!(Version::parse(text), None, "{text}");
        }
    }

    #[test]
    fn the_list_order_does_not_decide_the_update() {
        let releases = [
            release("v1.1.6", &["AltTabio-1.1.6-windows-x64.zip"]),
            release("v1.2.0", &["AltTabio-1.2.0-windows-x64.zip"]),
        ];

        assert_eq!(
            newest_windows_update(version("1.1.5"), &releases),
            Some(update("1.2.0"))
        );
    }

    #[test]
    fn windows_uses_its_own_archive_and_skips_unpublished_or_older_releases() {
        let mut draft = release("v2.0.0", &["AltTabio-2.0.0-windows-x64.zip"]);
        draft.draft = true;
        let mut prerelease = draft.clone();
        prerelease.draft = false;
        prerelease.prerelease = true;
        let releases = [
            draft,
            prerelease,
            release("v1.10.0", &["AltTabio-1.10.0-windows-x64.zip"]),
            release("v1.11.0", &["AltTabio-1.11.0-windows-arm64.zip"]),
            release("v1.9.0", &["AltTabio-1.9.0-windows-x64.zip"]),
        ];
        assert_eq!(
            newest_windows_update(version("1.9.0"), &releases),
            Some(update("1.10.0"))
        );
        assert_eq!(newest_windows_update(version("1.10.0"), &releases), None);
        assert_eq!(newest_windows_update(version("1.12.0"), &releases), None);
    }

    #[test]
    fn drafts_prereleases_and_odd_tags_are_never_updates() {
        let mut draft = release("v1.3.0", &["AltTabio-1.3.0-windows-x64.zip"]);
        draft.draft = true;
        let mut prerelease = release("v1.2.0", &["AltTabio-1.2.0-windows-x64.zip"]);
        prerelease.prerelease = true;
        let releases = [
            draft,
            prerelease,
            release("v1.1.7-beta", &["AltTabio-1.1.7-beta-windows-x64.zip"]),
            release("v1.1.6", &["AltTabio-1.1.5-windows-x64.zip"]),
        ];

        assert_eq!(newest_windows_update(version("1.1.5"), &releases), None);
    }
}
