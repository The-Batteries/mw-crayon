//! Minimal, dependency-free semantic version and version-range support.
//!
//! The add-on kernel deliberately avoids pulling in additional crates so the
//! crate keeps a small, auditable dependency surface.

use std::cmp::Ordering;
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::error::{OrmError, OrmResult};

/// A semantic version (`major.minor.patch[-prerelease][+build]`).
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Version {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
    pub pre_release: Option<String>,
    pub build: Option<String>,
}

impl Version {
    /// Parses a strict semantic version string.
    pub fn parse(raw: &str) -> OrmResult<Self> {
        let text = raw.trim();
        if text.is_empty() {
            return Err(OrmError::InvalidVersion("version must not be empty".into()));
        }

        let (without_build, build) = match text.split_once('+') {
            Some((head, tail)) => (head, Some(tail.to_owned())),
            None => (text, None),
        };
        if let Some(build) = build.as_deref() {
            if build.is_empty() || !build.chars().all(is_identifier_char) {
                return Err(OrmError::InvalidVersion(format!(
                    "invalid build metadata in version '{raw}'"
                )));
            }
        }

        let (core, pre_release) = match without_build.split_once('-') {
            Some((head, tail)) => (head, Some(tail.to_owned())),
            None => (without_build, None),
        };
        if let Some(pre) = pre_release.as_deref() {
            if pre.is_empty() || !pre.chars().all(is_identifier_char) {
                return Err(OrmError::InvalidVersion(format!(
                    "invalid pre-release in version '{raw}'"
                )));
            }
        }

        let parts: Vec<&str> = core.split('.').collect();
        if parts.len() != 3 {
            return Err(OrmError::InvalidVersion(format!(
                "version '{raw}' must have major.minor.patch form"
            )));
        }

        let major = parse_numeric(parts[0], raw)?;
        let minor = parse_numeric(parts[1], raw)?;
        let patch = parse_numeric(parts[2], raw)?;

        Ok(Self {
            major,
            minor,
            patch,
            pre_release,
            build,
        })
    }

    /// True when this version carries pre-release metadata.
    pub fn is_prerelease(&self) -> bool {
        self.pre_release.is_some()
    }
}

fn parse_numeric(part: &str, raw: &str) -> OrmResult<u64> {
    if part.is_empty() || !part.chars().all(|c| c.is_ascii_digit()) {
        return Err(OrmError::InvalidVersion(format!(
            "version '{raw}' contains a non-numeric component"
        )));
    }
    part.parse::<u64>().map_err(|_| {
        OrmError::InvalidVersion(format!("version '{raw}' contains an out-of-range component"))
    })
}

fn is_identifier_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '-'
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)?;
        if let Some(pre) = &self.pre_release {
            write!(f, "-{pre}")?;
        }
        if let Some(build) = &self.build {
            write!(f, "+{build}")?;
        }
        Ok(())
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Version {
    fn cmp(&self, other: &Self) -> Ordering {
        self.major
            .cmp(&other.major)
            .then_with(|| self.minor.cmp(&other.minor))
            .then_with(|| self.patch.cmp(&other.patch))
            .then_with(|| match (&self.pre_release, &other.pre_release) {
                (None, None) => Ordering::Equal,
                (None, Some(_)) => Ordering::Greater,
                (Some(_), None) => Ordering::Less,
                (Some(a), Some(b)) => a.cmp(b),
            })
    }
}

/// A single comparison inside a version range.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VersionComparator {
    Greater,
    GreaterEqual,
    Less,
    LessEqual,
    Equal,
    /// `^major.minor.patch`: compatible-with, allowing the same leading
    /// non-zero component and increasing the next component.
    Caret,
    /// `~major.minor.patch`: allows patch-level changes only.
    Tilde,
}

impl VersionComparator {
    fn parse(raw: &str) -> OrmResult<(Self, &str)> {
        let text = raw.trim();
        let (op, rest) = if let Some(rest) = text.strip_prefix(">=") {
            (Self::GreaterEqual, rest)
        } else if let Some(rest) = text.strip_prefix("<=") {
            (Self::LessEqual, rest)
        } else if let Some(rest) = text.strip_prefix('>') {
            (Self::Greater, rest)
        } else if let Some(rest) = text.strip_prefix('<') {
            (Self::Less, rest)
        } else if let Some(rest) = text.strip_prefix('^') {
            (Self::Caret, rest)
        } else if let Some(rest) = text.strip_prefix('~') {
            (Self::Tilde, rest)
        } else if let Some(rest) = text.strip_prefix('=') {
            (Self::Equal, rest)
        } else {
            (Self::Equal, text)
        };
        Ok((op, rest.trim()))
    }
}

/// A conjunction of comparators, e.g. `>=1.0,<2.0`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VersionRange {
    comparators: Vec<(VersionComparator, Version)>,
    raw: String,
}

impl VersionRange {
    /// Parses a version range. Comma-separated conjunctions are supported.
    pub fn parse(raw: &str) -> OrmResult<Self> {
        let text = raw.trim();
        if text.is_empty() {
            return Err(OrmError::InvalidVersionRange(
                "version range must not be empty".into(),
            ));
        }
        let mut comparators = Vec::new();
        for piece in text.split(',') {
            let piece = piece.trim();
            if piece.is_empty() {
                return Err(OrmError::InvalidVersionRange(format!(
                    "version range '{raw}' contains an empty comparator"
                )));
            }
            let (op, version_text) = VersionComparator::parse(piece)?;
            let version = Version::parse(version_text)?;
            comparators.push((op, version));
        }
        if comparators.is_empty() {
            return Err(OrmError::InvalidVersionRange(format!(
                "version range '{raw}' contains no comparator"
            )));
        }
        Ok(Self {
            comparators,
            raw: text.to_owned(),
        })
    }

    /// Returns true when `version` satisfies every comparator.
    pub fn matches(&self, version: &Version) -> bool {
        self.comparators
            .iter()
            .all(|(op, bound)| comparator_matches(op.clone(), bound, version))
    }

    /// Returns true when `version` satisfies every comparator.
    pub fn matches_str(&self, version: &str) -> OrmResult<bool> {
        let parsed = Version::parse(version)?;
        Ok(self.matches(&parsed))
    }
}

fn comparator_matches(op: VersionComparator, bound: &Version, version: &Version) -> bool {
    match op {
        VersionComparator::Greater => version > bound,
        VersionComparator::GreaterEqual => version >= bound,
        VersionComparator::Less => version < bound,
        VersionComparator::LessEqual => version <= bound,
        VersionComparator::Equal => version == bound,
        VersionComparator::Caret => {
            if version < bound {
                return false;
            }
            if bound.major > 0 {
                version.major == bound.major
            } else if bound.minor > 0 {
                version.major == 0 && version.minor == bound.minor
            } else {
                version.major == 0 && version.minor == 0 && version.patch == bound.patch
            }
        }
        VersionComparator::Tilde => {
            if version < bound {
                return false;
            }
            version.major == bound.major && version.minor == bound.minor
        }
    }
}

impl fmt::Display for VersionRange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.raw)
    }
}
