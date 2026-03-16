use std::collections::HashMap;

use super::semver::VersionRange;
use crate::errors::{AgiError, Result};

#[derive(Debug, Clone)]
pub struct VersionRequirement {
    pub requirer: String,
    pub range: VersionRange,
}

/// Check that all requirements for each package are mutually compatible.
/// If two requirements for the same package cannot overlap, return an error.
pub fn detect_conflicts(
    requirements: &HashMap<String, Vec<VersionRequirement>>,
) -> Result<()> {
    for (package, reqs) in requirements {
        for i in 0..reqs.len() {
            for j in (i + 1)..reqs.len() {
                if !reqs[i].range.overlaps(&reqs[j].range) {
                    return Err(AgiError::DependencyConflict {
                        package: package.clone(),
                        requirer_a: reqs[i].requirer.clone(),
                        range_a: reqs[i].range.to_string(),
                        requirer_b: reqs[j].requirer.clone(),
                        range_b: reqs[j].range.to_string(),
                    });
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use semver::Version;

    fn v(s: &str) -> Version {
        Version::parse(s).unwrap()
    }

    fn make_reqs(
        package: &str,
        items: Vec<(&str, VersionRange)>,
    ) -> HashMap<String, Vec<VersionRequirement>> {
        let mut map = HashMap::new();
        let reqs = items
            .into_iter()
            .map(|(requirer, range)| VersionRequirement {
                requirer: requirer.to_string(),
                range,
            })
            .collect();
        map.insert(package.to_string(), reqs);
        map
    }

    #[test]
    fn test_no_conflicts_compatible_ranges() {
        let reqs = make_reqs(
            "foo",
            vec![
                ("A", VersionRange::Caret(v("1.0.0"))),
                ("B", VersionRange::Caret(v("1.2.0"))),
            ],
        );
        assert!(detect_conflicts(&reqs).is_ok());
    }

    #[test]
    fn test_caret_conflict() {
        let reqs = make_reqs(
            "foo",
            vec![
                ("A", VersionRange::Caret(v("1.0.0"))),
                ("B", VersionRange::Caret(v("2.0.0"))),
            ],
        );
        assert!(detect_conflicts(&reqs).is_err());
    }

    #[test]
    fn test_compatible_tilde_ranges() {
        let reqs = make_reqs(
            "foo",
            vec![
                ("A", VersionRange::Tilde(v("1.2.0"))),
                ("B", VersionRange::Tilde(v("1.2.5"))),
            ],
        );
        assert!(detect_conflicts(&reqs).is_ok());
    }

    #[test]
    fn test_exact_version_conflict() {
        let reqs = make_reqs(
            "foo",
            vec![
                ("A", VersionRange::Exact(v("1.0.0"))),
                ("B", VersionRange::Exact(v("2.0.0"))),
            ],
        );
        assert!(detect_conflicts(&reqs).is_err());
    }

    #[test]
    fn test_error_message_names_packages() {
        let reqs = make_reqs(
            "my-pkg",
            vec![
                ("app-a", VersionRange::Caret(v("1.0.0"))),
                ("app-b", VersionRange::Caret(v("2.0.0"))),
            ],
        );
        match detect_conflicts(&reqs) {
            Err(AgiError::DependencyConflict {
                package,
                requirer_a,
                requirer_b,
                ..
            }) => {
                assert_eq!(package, "my-pkg");
                assert_eq!(requirer_a, "app-a");
                assert_eq!(requirer_b, "app-b");
            }
            other => panic!("Expected DependencyConflict, got {:?}", other),
        }
    }

    #[test]
    fn test_no_requirements_no_conflicts() {
        let reqs: HashMap<String, Vec<VersionRequirement>> = HashMap::new();
        assert!(detect_conflicts(&reqs).is_ok());
    }

    #[test]
    fn test_single_requirement_no_conflict() {
        let reqs = make_reqs("foo", vec![("A", VersionRange::Caret(v("1.0.0")))]);
        assert!(detect_conflicts(&reqs).is_ok());
    }
}
