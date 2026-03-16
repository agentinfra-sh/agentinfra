use std::collections::HashMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::errors::{AgiError, Result};

// ---------------------------------------------------------------------------
// Data types
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Manifest {
    pub spec: Option<String>,
    pub package: Option<PackageInfo>,
    pub author: Option<Author>,
    pub dependencies: Option<HashMap<String, String>>,
    pub mcp: Option<Vec<McpRequirement>>,
    pub pricing: Option<Pricing>,
    pub publish: Option<PublishConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackageInfo {
    pub name: Option<String>,
    pub version: Option<String>,
    #[serde(rename = "type")]
    pub package_type: Option<PackageType>,
    pub description: Option<String>,
    pub entry: Option<String>,
    pub license: Option<String>,
    pub repository: Option<String>,
    pub keywords: Option<Vec<String>>,
    pub platforms: Option<Vec<String>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PackageType {
    Skill,
    Hook,
    Mcp,
    Agent,
    Bundle,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Author {
    pub name: Option<String>,
    pub url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpRequirement {
    pub name: String,
    pub package: Option<String>,
    pub setup: Option<String>,
    pub env: Option<HashMap<String, McpEnvVar>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpEnvVar {
    pub required: Option<bool>,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pricing {
    pub amount: u64,
    pub currency: String,
    pub model: PricingModel,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum PricingModel {
    #[serde(rename = "one_time")]
    OneTime,
    #[serde(rename = "subscription")]
    Subscription,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PublishConfig {
    pub include: Vec<String>,
}

// ---------------------------------------------------------------------------
// Validation helpers
// ---------------------------------------------------------------------------

/// Validate that a package name follows the `@scope/name` format.
pub fn validate_package_name(name: &str) -> Result<()> {
    if !name.starts_with('@') {
        return Err(AgiError::InvalidPackageName {
            name: name.to_string(),
        });
    }
    // Must have exactly one '/' separating scope and name, with non-empty parts.
    let without_at = &name[1..];
    let parts: Vec<&str> = without_at.splitn(2, '/').collect();
    if parts.len() != 2 || parts[0].is_empty() || parts[1].is_empty() {
        return Err(AgiError::InvalidPackageName {
            name: name.to_string(),
        });
    }
    Ok(())
}

/// Validate that a version string is valid semver.
pub fn validate_semver(version: &str) -> Result<()> {
    semver::Version::parse(version).map_err(|e| AgiError::InvalidVersion {
        version: version.to_string(),
        reason: e.to_string(),
    })?;
    Ok(())
}

// ---------------------------------------------------------------------------
// Manifest implementation
// ---------------------------------------------------------------------------

impl Manifest {
    /// Parse a `Manifest` from raw TOML content and validate it.
    pub fn from_toml(content: &str) -> Result<Manifest> {
        let manifest: Manifest =
            toml::from_str(content).map_err(|e| AgiError::ManifestParse(e.to_string()))?;
        manifest.validate()?;
        Ok(manifest)
    }

    /// Read an `agi.toml` file from disk and parse it.
    pub fn from_path(path: &Path) -> Result<Manifest> {
        let content = std::fs::read_to_string(path)?;
        Self::from_toml(&content)
    }

    /// Generate a synthetic manifest for a legacy directory that only contains
    /// a `SKILL.md` file (no `agi.toml`).
    pub fn from_legacy_skill(skill_dir: &Path) -> Result<Manifest> {
        let skill_md = skill_dir.join("SKILL.md");
        if !skill_md.exists() {
            return Err(AgiError::FileNotFound { path: skill_md });
        }

        // Derive a package name from the directory name.
        let dir_name = skill_dir
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("unknown");

        let manifest = Manifest {
            spec: Some("1".to_string()),
            package: Some(PackageInfo {
                name: Some(format!("@legacy/{}", dir_name)),
                version: Some("0.1.0".to_string()),
                package_type: Some(PackageType::Skill),
                description: Some(format!("Legacy skill from {}", dir_name)),
                entry: Some("SKILL.md".to_string()),
                license: None,
                repository: None,
                keywords: None,
                platforms: None,
            }),
            author: None,
            dependencies: None,
            mcp: None,
            pricing: None,
            publish: None,
        };

        // Validate the synthetic manifest to be safe.
        manifest.validate()?;
        Ok(manifest)
    }

    /// Validate all required fields and format constraints.
    pub fn validate(&self) -> Result<()> {
        // spec is required
        let spec = self.spec.as_deref().ok_or_else(|| AgiError::ManifestMissingField {
            field: "spec".to_string(),
        })?;
        if spec != "1" {
            return Err(AgiError::UnsupportedSpecVersion {
                version: spec.to_string(),
            });
        }

        // package section is required
        let pkg = self.package.as_ref().ok_or_else(|| AgiError::ManifestMissingField {
            field: "package".to_string(),
        })?;

        // package.name is required
        let name = pkg.name.as_deref().ok_or_else(|| AgiError::ManifestMissingField {
            field: "package.name".to_string(),
        })?;
        validate_package_name(name)?;

        // package.version is required
        let version = pkg.version.as_deref().ok_or_else(|| AgiError::ManifestMissingField {
            field: "package.version".to_string(),
        })?;
        validate_semver(version)?;

        // package.type is required
        let pkg_type = pkg.package_type.as_ref().ok_or_else(|| AgiError::ManifestMissingField {
            field: "package.type".to_string(),
        })?;

        // entry is required for all types except bundle
        if *pkg_type != PackageType::Bundle && pkg.entry.is_none() {
            return Err(AgiError::ManifestMissingField {
                field: "package.entry".to_string(),
            });
        }

        Ok(())
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn minimal_skill_toml() -> String {
        r#"
spec = "1"

[package]
name = "@test/my-skill"
version = "1.0.0"
type = "skill"
entry = "SKILL.md"
"#
        .to_string()
    }

    // 1. Parse valid skill manifest
    #[test]
    fn test_parse_valid_skill_manifest() {
        let toml = r#"
spec = "1"

[package]
name = "@company/code-review"
version = "2.1.0"
type = "skill"
description = "A code review skill"
entry = "SKILL.md"
license = "MIT"
"#;
        let m = Manifest::from_toml(toml).unwrap();
        let pkg = m.package.unwrap();
        assert_eq!(pkg.name.unwrap(), "@company/code-review");
        assert_eq!(pkg.package_type.unwrap(), PackageType::Skill);
    }

    // 2. Parse valid hook manifest
    #[test]
    fn test_parse_valid_hook_manifest() {
        let toml = r#"
spec = "1"

[package]
name = "@hooks/pre-commit"
version = "0.5.0"
type = "hook"
entry = "hook.sh"
"#;
        let m = Manifest::from_toml(toml).unwrap();
        let pkg = m.package.unwrap();
        assert_eq!(pkg.package_type.unwrap(), PackageType::Hook);
    }

    // 3. Parse valid mcp manifest
    #[test]
    fn test_parse_valid_mcp_manifest() {
        let toml = r#"
spec = "1"

[package]
name = "@servers/db-query"
version = "1.0.0"
type = "mcp"
entry = "server.js"
"#;
        let m = Manifest::from_toml(toml).unwrap();
        let pkg = m.package.unwrap();
        assert_eq!(pkg.package_type.unwrap(), PackageType::Mcp);
    }

    // 4. Parse valid agent manifest
    #[test]
    fn test_parse_valid_agent_manifest() {
        let toml = r#"
spec = "1"

[package]
name = "@agents/assistant"
version = "3.0.0"
type = "agent"
entry = "agent.md"
"#;
        let m = Manifest::from_toml(toml).unwrap();
        let pkg = m.package.unwrap();
        assert_eq!(pkg.package_type.unwrap(), PackageType::Agent);
    }

    // 5. Parse valid bundle manifest (no entry field needed)
    #[test]
    fn test_parse_valid_bundle_manifest() {
        let toml = r#"
spec = "1"

[package]
name = "@bundles/full-stack"
version = "1.0.0"
type = "bundle"
description = "A meta-package bundle"
"#;
        let m = Manifest::from_toml(toml).unwrap();
        let pkg = m.package.unwrap();
        assert_eq!(pkg.package_type.unwrap(), PackageType::Bundle);
        assert!(pkg.entry.is_none());
    }

    // 6. Parse manifest with all optional sections
    #[test]
    fn test_parse_manifest_with_all_sections() {
        let toml = r#"
spec = "1"

[package]
name = "@full/featured"
version = "1.2.3"
type = "skill"
description = "Full featured manifest"
entry = "SKILL.md"
license = "MIT"
repository = "https://github.com/test/repo"
keywords = ["ai", "code"]
platforms = ["claude-code", "cursor"]

[author]
name = "testuser"
url = "https://example.com"

[dependencies]
"@scope/dep-a" = "^1.0.0"
"@scope/dep-b" = "~2.0.0"

[[mcp]]
name = "my-server"
package = "@scope/mcp-pkg"
setup = "scripts/setup.sh"
  [mcp.env]
  API_KEY = { required = true, description = "The API key" }

[pricing]
amount = 4900
currency = "usd"
model = "one_time"

[publish]
include = ["SKILL.md", "scripts/"]
"#;
        let m = Manifest::from_toml(toml).unwrap();
        assert!(m.author.is_some());
        assert!(m.dependencies.is_some());
        assert!(m.mcp.is_some());
        assert!(m.pricing.is_some());
        assert!(m.publish.is_some());

        let pricing = m.pricing.unwrap();
        assert_eq!(pricing.amount, 4900);
        assert_eq!(pricing.model, PricingModel::OneTime);

        let mcps = m.mcp.unwrap();
        assert_eq!(mcps.len(), 1);
        assert_eq!(mcps[0].name, "my-server");
        let env = mcps[0].env.as_ref().unwrap();
        assert!(env.contains_key("API_KEY"));
    }

    // 7. Parse minimal manifest (only required fields)
    #[test]
    fn test_parse_minimal_manifest() {
        let m = Manifest::from_toml(&minimal_skill_toml()).unwrap();
        let pkg = m.package.unwrap();
        assert_eq!(pkg.name.unwrap(), "@test/my-skill");
        assert!(m.author.is_none());
        assert!(m.dependencies.is_none());
        assert!(m.mcp.is_none());
        assert!(m.pricing.is_none());
        assert!(m.publish.is_none());
    }

    // 8. Reject missing spec field
    #[test]
    fn test_reject_missing_spec() {
        let toml = r#"
[package]
name = "@test/x"
version = "1.0.0"
type = "skill"
entry = "SKILL.md"
"#;
        let err = Manifest::from_toml(toml).unwrap_err();
        assert!(matches!(err, AgiError::ManifestMissingField { .. }));
    }

    // 9. Reject missing package name
    #[test]
    fn test_reject_missing_name() {
        let toml = r#"
spec = "1"

[package]
version = "1.0.0"
type = "skill"
entry = "SKILL.md"
"#;
        let err = Manifest::from_toml(toml).unwrap_err();
        assert!(matches!(err, AgiError::ManifestMissingField { .. }));
    }

    // 10. Reject missing version
    #[test]
    fn test_reject_missing_version() {
        let toml = r#"
spec = "1"

[package]
name = "@test/x"
type = "skill"
entry = "SKILL.md"
"#;
        let err = Manifest::from_toml(toml).unwrap_err();
        assert!(matches!(err, AgiError::ManifestMissingField { .. }));
    }

    // 11. Reject missing type
    #[test]
    fn test_reject_missing_type() {
        let toml = r#"
spec = "1"

[package]
name = "@test/x"
version = "1.0.0"
entry = "SKILL.md"
"#;
        let err = Manifest::from_toml(toml).unwrap_err();
        assert!(matches!(err, AgiError::ManifestMissingField { .. }));
    }

    // 12. Reject invalid semver version
    #[test]
    fn test_reject_invalid_semver() {
        let toml = r#"
spec = "1"

[package]
name = "@test/x"
version = "not-a-version"
type = "skill"
entry = "SKILL.md"
"#;
        let err = Manifest::from_toml(toml).unwrap_err();
        assert!(matches!(err, AgiError::InvalidVersion { .. }));
    }

    // 13. Reject invalid package name (no @ prefix)
    #[test]
    fn test_reject_name_no_at_prefix() {
        let toml = r#"
spec = "1"

[package]
name = "test/x"
version = "1.0.0"
type = "skill"
entry = "SKILL.md"
"#;
        let err = Manifest::from_toml(toml).unwrap_err();
        assert!(matches!(err, AgiError::InvalidPackageName { .. }));
    }

    // 14. Reject invalid package name (no scope separator)
    #[test]
    fn test_reject_name_no_scope_separator() {
        let toml = r#"
spec = "1"

[package]
name = "@testx"
version = "1.0.0"
type = "skill"
entry = "SKILL.md"
"#;
        let err = Manifest::from_toml(toml).unwrap_err();
        assert!(matches!(err, AgiError::InvalidPackageName { .. }));
    }

    // 15. Reject unknown package type
    #[test]
    fn test_reject_unknown_package_type() {
        let toml = r#"
spec = "1"

[package]
name = "@test/x"
version = "1.0.0"
type = "widget"
entry = "SKILL.md"
"#;
        let err = Manifest::from_toml(toml).unwrap_err();
        assert!(matches!(err, AgiError::ManifestParse(_)));
    }

    // 16. Reject unsupported spec version
    #[test]
    fn test_reject_unsupported_spec_version() {
        let toml = r#"
spec = "99"

[package]
name = "@test/x"
version = "1.0.0"
type = "skill"
entry = "SKILL.md"
"#;
        let err = Manifest::from_toml(toml).unwrap_err();
        assert!(matches!(err, AgiError::UnsupportedSpecVersion { .. }));
    }

    // 17. Reject missing entry for non-bundle types
    #[test]
    fn test_reject_missing_entry_for_non_bundle() {
        let toml = r#"
spec = "1"

[package]
name = "@test/x"
version = "1.0.0"
type = "skill"
"#;
        let err = Manifest::from_toml(toml).unwrap_err();
        assert!(matches!(err, AgiError::ManifestMissingField { .. }));
    }

    // 18. Parse manifest with dependencies
    #[test]
    fn test_parse_manifest_with_dependencies() {
        let toml = r#"
spec = "1"

[package]
name = "@test/dep-user"
version = "1.0.0"
type = "skill"
entry = "SKILL.md"

[dependencies]
"@scope/foo" = "^1.0.0"
"@scope/bar" = "~2.3.0"
"#;
        let m = Manifest::from_toml(toml).unwrap();
        let deps = m.dependencies.unwrap();
        assert_eq!(deps.len(), 2);
        assert_eq!(deps.get("@scope/foo").unwrap(), "^1.0.0");
        assert_eq!(deps.get("@scope/bar").unwrap(), "~2.3.0");
    }

    // 19. Parse manifest with pricing section
    #[test]
    fn test_parse_manifest_with_pricing() {
        let toml = r#"
spec = "1"

[package]
name = "@test/paid"
version = "1.0.0"
type = "skill"
entry = "SKILL.md"

[pricing]
amount = 1999
currency = "usd"
model = "subscription"
"#;
        let m = Manifest::from_toml(toml).unwrap();
        let p = m.pricing.unwrap();
        assert_eq!(p.amount, 1999);
        assert_eq!(p.currency, "usd");
        assert_eq!(p.model, PricingModel::Subscription);
    }

    // 20. Parse manifest with publish section
    #[test]
    fn test_parse_manifest_with_publish() {
        let toml = r#"
spec = "1"

[package]
name = "@test/pub"
version = "1.0.0"
type = "skill"
entry = "SKILL.md"

[publish]
include = ["SKILL.md", "scripts/", "README.md"]
"#;
        let m = Manifest::from_toml(toml).unwrap();
        let pub_cfg = m.publish.unwrap();
        assert_eq!(pub_cfg.include.len(), 3);
        assert_eq!(pub_cfg.include[0], "SKILL.md");
    }

    // 21. Generate synthetic manifest from legacy SKILL.md directory
    #[test]
    fn test_legacy_skill_synthetic_manifest() {
        let dir = tempfile::tempdir().unwrap();
        let skill_path = dir.path().join("SKILL.md");
        let mut f = std::fs::File::create(&skill_path).unwrap();
        writeln!(f, "# My Skill").unwrap();

        let m = Manifest::from_legacy_skill(dir.path()).unwrap();
        let pkg = m.package.unwrap();
        assert_eq!(pkg.package_type.unwrap(), PackageType::Skill);
        assert_eq!(pkg.entry.unwrap(), "SKILL.md");
        assert_eq!(pkg.version.unwrap(), "0.1.0");
        // Name should be derived from dir name
        let name = pkg.name.unwrap();
        assert!(name.starts_with("@legacy/"));
    }

    // 22. Reject empty TOML
    #[test]
    fn test_reject_empty_toml() {
        let err = Manifest::from_toml("").unwrap_err();
        assert!(matches!(
            err,
            AgiError::ManifestMissingField { .. }
        ));
    }

    // 23. Reject non-TOML content
    #[test]
    fn test_reject_non_toml_content() {
        let err = Manifest::from_toml("this is not { valid [ toml }}}").unwrap_err();
        assert!(matches!(err, AgiError::ManifestParse(_)));
    }

    // Additional: validate_package_name helper directly
    #[test]
    fn test_validate_package_name_valid() {
        assert!(validate_package_name("@scope/name").is_ok());
        assert!(validate_package_name("@my-org/my-tool").is_ok());
    }

    #[test]
    fn test_validate_package_name_empty_parts() {
        assert!(validate_package_name("@/name").is_err());
        assert!(validate_package_name("@scope/").is_err());
    }

    // Additional: validate_semver helper directly
    #[test]
    fn test_validate_semver_valid() {
        assert!(validate_semver("1.0.0").is_ok());
        assert!(validate_semver("0.0.1-alpha.1").is_ok());
    }

    #[test]
    fn test_validate_semver_invalid() {
        assert!(validate_semver("1.0").is_err());
        assert!(validate_semver("abc").is_err());
    }

    // Additional: from_legacy_skill with missing SKILL.md
    #[test]
    fn test_legacy_skill_missing_file() {
        let dir = tempfile::tempdir().unwrap();
        let err = Manifest::from_legacy_skill(dir.path()).unwrap_err();
        assert!(matches!(err, AgiError::FileNotFound { .. }));
    }
}
