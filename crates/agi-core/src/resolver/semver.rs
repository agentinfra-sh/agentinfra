use std::fmt;

use semver::Version;

use crate::errors::{AgiError, Result};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VersionRange {
    Exact(Version),
    Caret(Version),
    Tilde(Version),
    GreaterThanOrEqual(Version),
    GreaterThan(Version),
    LessThanOrEqual(Version),
    LessThan(Version),
    Wildcard,
}

impl VersionRange {
    pub fn parse(input: &str) -> Result<VersionRange> {
        let input = input.trim();

        if input.is_empty() {
            return Err(AgiError::InvalidVersionRange {
                range: input.to_string(),
                reason: "empty version range".to_string(),
            });
        }

        if input == "*" {
            return Ok(VersionRange::Wildcard);
        }

        if let Some(rest) = input.strip_prefix('^') {
            let version = parse_version(rest, input)?;
            return Ok(VersionRange::Caret(version));
        }

        if let Some(rest) = input.strip_prefix('~') {
            let version = parse_version(rest, input)?;
            return Ok(VersionRange::Tilde(version));
        }

        if let Some(rest) = input.strip_prefix(">=") {
            let version = parse_version(rest.trim_start(), input)?;
            return Ok(VersionRange::GreaterThanOrEqual(version));
        }

        if let Some(rest) = input.strip_prefix('>') {
            let version = parse_version(rest.trim_start(), input)?;
            return Ok(VersionRange::GreaterThan(version));
        }

        if let Some(rest) = input.strip_prefix("<=") {
            let version = parse_version(rest.trim_start(), input)?;
            return Ok(VersionRange::LessThanOrEqual(version));
        }

        if let Some(rest) = input.strip_prefix('<') {
            let version = parse_version(rest.trim_start(), input)?;
            return Ok(VersionRange::LessThan(version));
        }

        if let Some(rest) = input.strip_prefix('=') {
            let version = parse_version(rest.trim_start(), input)?;
            return Ok(VersionRange::Exact(version));
        }

        // No operator — treat as exact
        let version = parse_version(input, input)?;
        Ok(VersionRange::Exact(version))
    }

    pub fn matches(&self, version: &Version) -> bool {
        match self {
            VersionRange::Wildcard => true,
            VersionRange::Exact(v) => version == v,
            VersionRange::GreaterThanOrEqual(v) => version >= v,
            VersionRange::GreaterThan(v) => version > v,
            VersionRange::LessThanOrEqual(v) => version <= v,
            VersionRange::LessThan(v) => version < v,
            VersionRange::Caret(v) => {
                if version < v {
                    return false;
                }
                if v.major != 0 {
                    // ^1.2.3 => >=1.2.3, <2.0.0
                    version.major == v.major
                } else if v.minor != 0 {
                    // ^0.2.3 => >=0.2.3, <0.3.0
                    version.major == 0 && version.minor == v.minor
                } else {
                    // ^0.0.3 => >=0.0.3, <0.0.4
                    version.major == 0 && version.minor == 0 && version.patch == v.patch
                }
            }
            VersionRange::Tilde(v) => {
                // ~1.2.3 => >=1.2.3, <1.3.0
                if version < v {
                    return false;
                }
                version.major == v.major && version.minor == v.minor
            }
        }
    }

    pub fn overlaps(&self, other: &VersionRange) -> bool {
        // Strategy: check if there exists any version that satisfies both ranges.
        // We compute the effective [min, max) for each range and check overlap.
        let (min_a, max_a, min_inc_a) = self.effective_bounds();
        let (min_b, max_b, min_inc_b) = other.effective_bounds();

        // Two intervals [a, b) and [c, d) overlap if a < d && c < b
        // But we need to handle inclusive/exclusive bounds properly.
        // For simplicity, use a sampling approach combined with bound analysis.

        // If either is wildcard, they overlap (wildcard matches everything)
        if matches!(self, VersionRange::Wildcard) || matches!(other, VersionRange::Wildcard) {
            return true;
        }

        // For exact versions, just check if the other range matches it
        if let VersionRange::Exact(v) = self {
            return other.matches(v);
        }
        if let VersionRange::Exact(v) = other {
            return self.matches(v);
        }

        // Check bound overlap
        // max is None means unbounded above
        // We need: min_a < max_b AND min_b < max_a

        let a_below_b_max = match &max_b {
            Some(max) => {
                if min_inc_a {
                    &min_a < max
                } else {
                    // min_a is exclusive, so need something strictly above min_a below max_b
                    &min_a < max
                }
            }
            None => true, // b has no upper bound
        };

        let b_below_a_max = match &max_a {
            Some(max) => {
                if min_inc_b {
                    &min_b < max
                } else {
                    &min_b < max
                }
            }
            None => true,
        };

        a_below_b_max && b_below_a_max
    }

    /// Returns (min_version, max_version_exclusive_or_none, min_inclusive)
    fn effective_bounds(&self) -> (Version, Option<Version>, bool) {
        let zero = Version::new(0, 0, 0);
        match self {
            VersionRange::Wildcard => (zero, None, true),
            VersionRange::Exact(v) => (v.clone(), Some(next_patch(v)), true),
            VersionRange::GreaterThanOrEqual(v) => (v.clone(), None, true),
            VersionRange::GreaterThan(v) => (next_patch(v), None, true),
            VersionRange::LessThanOrEqual(v) => (zero, Some(next_patch(v)), true),
            VersionRange::LessThan(v) => (zero, Some(v.clone()), true),
            VersionRange::Caret(v) => {
                let max = if v.major != 0 {
                    Version::new(v.major + 1, 0, 0)
                } else if v.minor != 0 {
                    Version::new(0, v.minor + 1, 0)
                } else {
                    Version::new(0, 0, v.patch + 1)
                };
                (v.clone(), Some(max), true)
            }
            VersionRange::Tilde(v) => {
                let max = Version::new(v.major, v.minor + 1, 0);
                (v.clone(), Some(max), true)
            }
        }
    }
}

fn next_patch(v: &Version) -> Version {
    Version::new(v.major, v.minor, v.patch + 1)
}

fn parse_version(s: &str, original: &str) -> Result<Version> {
    Version::parse(s.trim()).map_err(|e| AgiError::InvalidVersionRange {
        range: original.to_string(),
        reason: e.to_string(),
    })
}

impl fmt::Display for VersionRange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            VersionRange::Exact(v) => write!(f, "={}", v),
            VersionRange::Caret(v) => write!(f, "^{}", v),
            VersionRange::Tilde(v) => write!(f, "~{}", v),
            VersionRange::GreaterThanOrEqual(v) => write!(f, ">={}", v),
            VersionRange::GreaterThan(v) => write!(f, ">{}", v),
            VersionRange::LessThanOrEqual(v) => write!(f, "<={}", v),
            VersionRange::LessThan(v) => write!(f, "<{}", v),
            VersionRange::Wildcard => write!(f, "*"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(s: &str) -> Version {
        Version::parse(s).unwrap()
    }

    #[test]
    fn test_parse_exact() {
        assert_eq!(VersionRange::parse("=1.0.0").unwrap(), VersionRange::Exact(v("1.0.0")));
        assert_eq!(VersionRange::parse("1.0.0").unwrap(), VersionRange::Exact(v("1.0.0")));
    }

    #[test]
    fn test_parse_caret() {
        assert_eq!(VersionRange::parse("^1.2.3").unwrap(), VersionRange::Caret(v("1.2.3")));
    }

    #[test]
    fn test_parse_tilde() {
        assert_eq!(VersionRange::parse("~1.2.3").unwrap(), VersionRange::Tilde(v("1.2.3")));
    }

    #[test]
    fn test_parse_comparison_operators() {
        assert_eq!(VersionRange::parse(">=1.0.0").unwrap(), VersionRange::GreaterThanOrEqual(v("1.0.0")));
        assert_eq!(VersionRange::parse(">1.0.0").unwrap(), VersionRange::GreaterThan(v("1.0.0")));
        assert_eq!(VersionRange::parse("<=1.0.0").unwrap(), VersionRange::LessThanOrEqual(v("1.0.0")));
        assert_eq!(VersionRange::parse("<1.0.0").unwrap(), VersionRange::LessThan(v("1.0.0")));
    }

    #[test]
    fn test_parse_wildcard() {
        assert_eq!(VersionRange::parse("*").unwrap(), VersionRange::Wildcard);
    }

    #[test]
    fn test_parse_invalid() {
        assert!(VersionRange::parse("").is_err());
        assert!(VersionRange::parse("abc").is_err());
        assert!(VersionRange::parse("^abc").is_err());
        assert!(VersionRange::parse(">=not.a.version").is_err());
    }

    #[test]
    fn test_matches_exact() {
        let range = VersionRange::Exact(v("1.0.0"));
        assert!(range.matches(&v("1.0.0")));
        assert!(!range.matches(&v("1.0.1")));
        assert!(!range.matches(&v("2.0.0")));
    }

    #[test]
    fn test_matches_wildcard() {
        let range = VersionRange::Wildcard;
        assert!(range.matches(&v("0.0.0")));
        assert!(range.matches(&v("1.2.3")));
        assert!(range.matches(&v("99.99.99")));
    }

    #[test]
    fn test_matches_caret_major() {
        // ^1.2.3 => >=1.2.3, <2.0.0
        let range = VersionRange::Caret(v("1.2.3"));
        assert!(range.matches(&v("1.2.3")));
        assert!(range.matches(&v("1.9.9")));
        assert!(!range.matches(&v("2.0.0")));
        assert!(!range.matches(&v("1.2.2")));
    }

    #[test]
    fn test_matches_caret_zero_minor() {
        // ^0.2.3 => >=0.2.3, <0.3.0
        let range = VersionRange::Caret(v("0.2.3"));
        assert!(range.matches(&v("0.2.3")));
        assert!(range.matches(&v("0.2.9")));
        assert!(!range.matches(&v("0.3.0")));
        assert!(!range.matches(&v("0.2.2")));
    }

    #[test]
    fn test_matches_caret_zero_zero() {
        // ^0.0.3 => >=0.0.3, <0.0.4
        let range = VersionRange::Caret(v("0.0.3"));
        assert!(range.matches(&v("0.0.3")));
        assert!(!range.matches(&v("0.0.4")));
        assert!(!range.matches(&v("0.0.2")));
    }

    #[test]
    fn test_matches_tilde() {
        // ~1.2.3 => >=1.2.3, <1.3.0
        let range = VersionRange::Tilde(v("1.2.3"));
        assert!(range.matches(&v("1.2.3")));
        assert!(range.matches(&v("1.2.9")));
        assert!(!range.matches(&v("1.3.0")));
        assert!(!range.matches(&v("1.2.2")));
    }

    #[test]
    fn test_matches_gte() {
        let range = VersionRange::GreaterThanOrEqual(v("1.0.0"));
        assert!(range.matches(&v("1.0.0")));
        assert!(range.matches(&v("2.0.0")));
        assert!(!range.matches(&v("0.9.9")));
    }

    #[test]
    fn test_matches_gt() {
        let range = VersionRange::GreaterThan(v("1.0.0"));
        assert!(!range.matches(&v("1.0.0")));
        assert!(range.matches(&v("1.0.1")));
    }

    #[test]
    fn test_matches_lte() {
        let range = VersionRange::LessThanOrEqual(v("1.0.0"));
        assert!(range.matches(&v("1.0.0")));
        assert!(range.matches(&v("0.9.9")));
        assert!(!range.matches(&v("1.0.1")));
    }

    #[test]
    fn test_matches_lt() {
        let range = VersionRange::LessThan(v("1.0.0"));
        assert!(!range.matches(&v("1.0.0")));
        assert!(range.matches(&v("0.9.9")));
    }

    #[test]
    fn test_display_roundtrip() {
        let cases = vec![
            "^1.2.3", "~1.2.3", ">=1.0.0", ">1.0.0",
            "<=1.0.0", "<1.0.0", "=1.0.0", "*",
        ];
        for case in cases {
            let range = VersionRange::parse(case).unwrap();
            let displayed = range.to_string();
            let reparsed = VersionRange::parse(&displayed).unwrap();
            assert_eq!(range, reparsed, "roundtrip failed for {}", case);
        }
    }

    #[test]
    fn test_overlaps_wildcard() {
        let w = VersionRange::Wildcard;
        let c = VersionRange::Caret(v("1.0.0"));
        assert!(w.overlaps(&c));
        assert!(c.overlaps(&w));
    }

    #[test]
    fn test_overlaps_exact() {
        let a = VersionRange::Exact(v("1.0.0"));
        let b = VersionRange::Caret(v("1.0.0"));
        assert!(a.overlaps(&b));

        let c = VersionRange::Exact(v("2.0.0"));
        assert!(!a.overlaps(&c));
    }

    #[test]
    fn test_overlaps_disjoint_carets() {
        let a = VersionRange::Caret(v("1.0.0"));
        let b = VersionRange::Caret(v("2.0.0"));
        assert!(!a.overlaps(&b));
    }

    #[test]
    fn test_overlaps_compatible_tildes() {
        let a = VersionRange::Tilde(v("1.2.0"));
        let b = VersionRange::Tilde(v("1.2.5"));
        assert!(a.overlaps(&b));
    }
}

#[cfg(test)]
mod proptests {
    use super::*;
    use proptest::prelude::*;

    proptest! {
        #[test]
        fn parse_never_panics(s in "\\PC{0,50}") {
            let _ = VersionRange::parse(&s);
        }

        #[test]
        fn caret_matches_own_version(
            major in 0u64..100,
            minor in 0u64..100,
            patch in 0u64..100,
        ) {
            let ver = Version::new(major, minor, patch);
            let range = VersionRange::Caret(ver.clone());
            prop_assert!(range.matches(&ver));
        }

        #[test]
        fn display_roundtrip(
            major in 0u64..100,
            minor in 0u64..100,
            patch in 0u64..100,
            op in 0usize..8,
        ) {
            let ver = Version::new(major, minor, patch);
            let range = match op {
                0 => VersionRange::Exact(ver),
                1 => VersionRange::Caret(ver),
                2 => VersionRange::Tilde(ver),
                3 => VersionRange::GreaterThanOrEqual(ver),
                4 => VersionRange::GreaterThan(ver),
                5 => VersionRange::LessThanOrEqual(ver),
                6 => VersionRange::LessThan(ver),
                _ => VersionRange::Wildcard,
            };
            let displayed = range.to_string();
            let reparsed = VersionRange::parse(&displayed).unwrap();
            prop_assert_eq!(range, reparsed);
        }
    }
}
