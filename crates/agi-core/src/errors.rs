use std::path::PathBuf;
use thiserror::Error;

const BUG_REPORT_URL: &str = "https://github.com/agentinfra-sh/agentinfra/issues/new?template=bug_report.yml";

#[derive(Error, Debug)]
pub enum AgiError {
    // Manifest errors
    #[error("Failed to parse agi.toml: {0}")]
    ManifestParse(String),

    #[error("Invalid agi.toml: {field} is required but missing")]
    ManifestMissingField { field: String },

    #[error("Invalid package name '{name}': package names must be in @scope/name format")]
    InvalidPackageName { name: String },

    #[error("Invalid package type '{pkg_type}': must be one of skill, hook, mcp, agent, bundle")]
    InvalidPackageType { pkg_type: String },

    #[error("Invalid semver version '{version}': {reason}")]
    InvalidVersion { version: String, reason: String },

    #[error("Unsupported spec version '{version}': this version of agi supports spec version 1")]
    UnsupportedSpecVersion { version: String },

    #[error("Invalid semver range '{range}': {reason}")]
    InvalidVersionRange { range: String, reason: String },

    // Lockfile errors
    #[error("Failed to parse agi.lock: {0}")]
    LockfileParse(String),

    #[error("Lockfile is corrupt or invalid: {0}")]
    LockfileCorrupt(String),

    #[error("Lockfile version {found} is not supported (expected {expected})")]
    LockfileVersionMismatch { expected: u32, found: u32 },

    // Resolver errors
    #[error("Dependency conflict: {package} is required at incompatible versions:\n  {requirer_a} requires {range_a}\n  {requirer_b} requires {range_b}")]
    DependencyConflict {
        package: String,
        requirer_a: String,
        range_a: String,
        requirer_b: String,
        range_b: String,
    },

    #[error("Circular dependency detected: {}", cycle.join(" -> "))]
    CircularDependency { cycle: Vec<String> },

    #[error("Package '{name}' not found in the registry")]
    PackageNotFound { name: String },

    #[error("No version of '{name}' satisfies the requirement '{range}'")]
    NoMatchingVersion { name: String, range: String },

    // Registry / network errors
    #[error("Registry request failed: {0}")]
    RegistryError(String),

    #[error("Network error: {0}. Check your internet connection or try --offline")]
    NetworkError(String),

    #[error("Authentication required. Run 'agi login' to authenticate.")]
    AuthRequired,

    #[error("License required for '{package}'. Purchase at https://agentinfra.sh/checkout/{package}")]
    LicenseRequired { package: String },

    #[error("License key '{key}' is invalid or expired for package '{package}'")]
    LicenseInvalid { key: String, package: String },

    // Installer errors
    #[error("Entry file '{entry}' not found in package '{package}'")]
    EntryFileNotFound { package: String, entry: String },

    #[error("Failed to install package '{package}': {reason}")]
    InstallFailed { package: String, reason: String },

    // Checksum errors
    #[error("Checksum mismatch for '{package}': expected {expected}, got {actual}")]
    ChecksumMismatch {
        package: String,
        expected: String,
        actual: String,
    },

    // MCP errors
    #[error("MCP server '{server}' failed health check: {reason}")]
    McpHealthCheckFailed { server: String, reason: String },

    #[error("MCP server '{server}' requires environment variable '{var}' which is not set")]
    McpMissingEnvVar { server: String, var: String },

    #[error("No supported agent platform detected. Install Claude Code, Cursor, or another supported platform.")]
    NoPlatformDetected,

    // File system errors
    #[error("File not found: {}", path.display())]
    FileNotFound { path: PathBuf },

    #[error("Permission denied: {}", path.display())]
    PermissionDenied { path: PathBuf },

    // IO wrapper
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    // Publish errors
    #[error("Cannot publish: {reason}")]
    PublishError { reason: String },

    // Internal / unexpected errors
    #[error("Internal error: {message}\n\nIf this looks like a bug: {}", BUG_REPORT_URL)]
    Internal { message: String },
}

pub type Result<T> = std::result::Result<T, AgiError>;
