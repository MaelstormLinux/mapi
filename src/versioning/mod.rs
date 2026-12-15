//! Interface versioning and compatibility management.
//!
//! This module provides version identifiers for interfaces and contracts,
//! along with compatibility checking mechanisms.

use crate::contracts::SchemaVersion;
use crate::errors::{Error, Result};
use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;

/// Interface version identifier.
///
/// Represents the version of an interface contract that a utility implements.
/// Uses semantic versioning with major.minor.patch format.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct InterfaceVersion {
    major: u64,
    minor: u64,
    patch: u64,
}

impl InterfaceVersion {
    /// Current interface version for mapi.
    pub const CURRENT: InterfaceVersion = InterfaceVersion { major: 0, minor: 1, patch: 0 };

    /// Minimum supported interface version.
    pub const MIN_SUPPORTED: InterfaceVersion = InterfaceVersion { major: 0, minor: 1, patch: 0 };

    /// Create a new interface version.
    pub const fn new(
        major: u64,
        minor: u64,
        patch: u64,
    ) -> Self {
        Self { major, minor, patch }
    }

    /// Parse a version from a string.
    pub fn parse(s: &str) -> Result<Self> {
        let parts: Vec<&str> = s.split('.').collect();
        if parts.len() != 3 {
            return Err(Error::schema_validation_error(format!(
                "invalid version format: {} (expected major.minor.patch)",
                s
            )));
        }
        let major = parts[0].parse().map_err(|_| {
            Error::schema_validation_error(format!("invalid major version: {}", parts[0]))
        })?;
        let minor = parts[1].parse().map_err(|_| {
            Error::schema_validation_error(format!("invalid minor version: {}", parts[1]))
        })?;
        let patch = parts[2].parse().map_err(|_| {
            Error::schema_validation_error(format!("invalid patch version: {}", parts[2]))
        })?;
        Ok(Self::new(major, minor, patch))
    }

    /// Get the major version number.
    pub const fn major(&self) -> u64 {
        self.major
    }

    /// Get the minor version number.
    pub const fn minor(&self) -> u64 {
        self.minor
    }

    /// Get the patch version number.
    pub const fn patch(&self) -> u64 {
        self.patch
    }

    /// Check if this version is compatible with another (same major version).
    pub const fn is_compatible_with(
        &self,
        other: &InterfaceVersion,
    ) -> bool {
        self.major == other.major
    }

    /// Check if this is a breaking change from another version.
    pub const fn is_breaking_change_from(
        &self,
        other: &InterfaceVersion,
    ) -> bool {
        self.major != other.major
    }

    /// Check if this version satisfies a requirement.
    pub fn satisfies(
        &self,
        req: &str,
    ) -> Result<bool> {
        let version = semver::Version::new(self.major, self.minor, self.patch);
        let version_req = semver::VersionReq::from_str(req)
            .map_err(|e| Error::schema_validation_error(e.to_string()))?;
        Ok(version_req.matches(&version))
    }

    /// Get the next patch version.
    pub const fn next_patch(&self) -> Self {
        Self::new(self.major, self.minor, self.patch + 1)
    }

    /// Get the next minor version (resets patch).
    pub const fn next_minor(&self) -> Self {
        Self::new(self.major, self.minor + 1, 0)
    }

    /// Get the next major version (resets minor and patch).
    pub const fn next_major(&self) -> Self {
        Self::new(self.major + 1, 0, 0)
    }

    /// Convert to SchemaVersion for compatibility with mcore.
    pub fn to_schema_version(&self) -> SchemaVersion {
        SchemaVersion::new(self.major, self.minor, self.patch)
    }

    /// Create from SchemaVersion.
    pub fn from_schema_version(v: SchemaVersion) -> Self {
        Self::new(v.major(), v.minor(), v.patch())
    }
}

impl Default for InterfaceVersion {
    fn default() -> Self {
        Self::CURRENT
    }
}

impl fmt::Display for InterfaceVersion {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

impl FromStr for InterfaceVersion {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self> {
        Self::parse(s)
    }
}

impl From<semver::Version> for InterfaceVersion {
    fn from(v: semver::Version) -> Self {
        Self::new(v.major, v.minor, v.patch)
    }
}

impl From<InterfaceVersion> for semver::Version {
    fn from(v: InterfaceVersion) -> Self {
        semver::Version::new(v.major, v.minor, v.patch)
    }
}

/// Version compatibility information.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VersionCompatibility {
    /// The version being checked.
    pub version: InterfaceVersion,
    /// The expected/current version.
    pub expected_version: InterfaceVersion,
    /// Whether the version is compatible.
    pub compatible: bool,
    /// Whether a migration is required.
    pub migration_required: bool,
    /// Description of any breaking changes.
    pub breaking_changes: Vec<String>,
    /// Migration steps if applicable.
    pub migration_steps: Vec<String>,
}

impl VersionCompatibility {
    /// Check compatibility between two versions.
    pub fn check(
        version: InterfaceVersion,
        expected_version: InterfaceVersion,
    ) -> Self {
        let compatible = version.is_compatible_with(&expected_version);
        let migration_required = !compatible;
        let breaking_changes = if version.is_breaking_change_from(&expected_version) {
            vec![format!("Major version change from {} to {}", version, expected_version)]
        } else {
            vec![]
        };
        let migration_steps = if migration_required {
            vec!["Update utility to implement the new interface version".to_string()]
        } else {
            vec![]
        };

        Self {
            version,
            expected_version,
            compatible,
            migration_required,
            breaking_changes,
            migration_steps,
        }
    }

    /// Check if compatible.
    pub fn is_compatible(&self) -> bool {
        self.compatible
    }
}

/// Trait for types that implement a versioned interface.
pub trait VersionedInterface {
    /// The interface version this type implements.
    const INTERFACE_VERSION: InterfaceVersion;

    /// Get the interface version at runtime.
    fn interface_version(&self) -> InterfaceVersion {
        Self::INTERFACE_VERSION
    }

    /// Check if this implementation is compatible with a given version.
    fn is_compatible_with(
        &self,
        version: InterfaceVersion,
    ) -> bool {
        Self::INTERFACE_VERSION.is_compatible_with(&version)
    }

    /// Get compatibility information with a given version.
    fn compatibility_with(
        &self,
        version: InterfaceVersion,
    ) -> VersionCompatibility {
        VersionCompatibility::check(Self::INTERFACE_VERSION, version)
    }
}

/// Supported interface versions registry.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InterfaceVersionRegistry {
    supported_versions: Vec<InterfaceVersion>,
    deprecated_versions: Vec<InterfaceVersion>,
}

impl InterfaceVersionRegistry {
    /// Create a new registry with current version.
    pub fn new() -> Self {
        Self {
            supported_versions: vec![InterfaceVersion::CURRENT],
            deprecated_versions: Vec::new(),
        }
    }

    /// Add a supported version.
    pub fn add_supported(
        mut self,
        version: InterfaceVersion,
    ) -> Self {
        if !self.supported_versions.contains(&version) {
            self.supported_versions.push(version);
            self.supported_versions.sort();
        }
        self
    }

    /// Add a deprecated version.
    pub fn add_deprecated(
        mut self,
        version: InterfaceVersion,
    ) -> Self {
        if !self.deprecated_versions.contains(&version) {
            self.deprecated_versions.push(version);
            self.deprecated_versions.sort();
        }
        self
    }

    /// Check if a version is supported.
    pub fn is_supported(
        &self,
        version: &InterfaceVersion,
    ) -> bool {
        self.supported_versions.contains(version)
    }

    /// Check if a version is deprecated.
    pub fn is_deprecated(
        &self,
        version: &InterfaceVersion,
    ) -> bool {
        self.deprecated_versions.contains(version)
    }

    /// Get all supported versions.
    pub fn supported_versions(&self) -> &[InterfaceVersion] {
        &self.supported_versions
    }

    /// Get all deprecated versions.
    pub fn deprecated_versions(&self) -> &[InterfaceVersion] {
        &self.deprecated_versions
    }

    /// Get the latest supported version.
    pub fn latest(&self) -> InterfaceVersion {
        *self.supported_versions.last().unwrap_or(&InterfaceVersion::CURRENT)
    }

    /// Get the minimum supported version.
    pub fn minimum(&self) -> InterfaceVersion {
        *self.supported_versions.first().unwrap_or(&InterfaceVersion::MIN_SUPPORTED)
    }

    /// Check if a version is compatible with any supported version.
    pub fn is_compatible(
        &self,
        version: &InterfaceVersion,
    ) -> bool {
        self.supported_versions.iter().any(|v| v.is_compatible_with(version))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_interface_version_creation() {
        let v = InterfaceVersion::new(1, 2, 3);
        assert_eq!(v.major(), 1);
        assert_eq!(v.minor(), 2);
        assert_eq!(v.patch(), 3);
    }

    #[test]
    fn test_interface_version_parse() {
        let v = InterfaceVersion::parse("1.2.3").unwrap();
        assert_eq!(v.major(), 1);
        assert_eq!(v.minor(), 2);
        assert_eq!(v.patch(), 3);
    }

    #[test]
    fn test_interface_version_parse_invalid() {
        let result = InterfaceVersion::parse("not-a-version");
        assert!(result.is_err());

        let result = InterfaceVersion::parse("1.2");
        assert!(result.is_err());
    }

    #[test]
    fn test_interface_version_satisfies() {
        let v = InterfaceVersion::parse("1.2.3").unwrap();
        assert!(v.satisfies(">=1.0.0").unwrap());
        assert!(v.satisfies("^1.0.0").unwrap());
        assert!(!v.satisfies(">=2.0.0").unwrap());
    }

    #[test]
    fn test_interface_version_compatibility() {
        let v1 = InterfaceVersion::parse("1.0.0").unwrap();
        let v2 = InterfaceVersion::parse("1.2.3").unwrap();
        let v3 = InterfaceVersion::parse("2.0.0").unwrap();

        assert!(v1.is_compatible_with(&v2));
        assert!(v2.is_compatible_with(&v1));
        assert!(!v1.is_compatible_with(&v3));
        assert!(!v3.is_compatible_with(&v1));
    }

    #[test]
    fn test_interface_version_breaking_change() {
        let v1 = InterfaceVersion::parse("1.0.0").unwrap();
        let v2 = InterfaceVersion::parse("1.5.0").unwrap();
        let v3 = InterfaceVersion::parse("2.0.0").unwrap();

        assert!(!v1.is_breaking_change_from(&v2));
        assert!(!v2.is_breaking_change_from(&v1));
        assert!(v1.is_breaking_change_from(&v3));
        assert!(v3.is_breaking_change_from(&v1));
    }

    #[test]
    fn test_interface_version_next() {
        let v = InterfaceVersion::parse("1.2.3").unwrap();
        assert_eq!(v.next_patch().to_string(), "1.2.4");
        assert_eq!(v.next_minor().to_string(), "1.3.0");
        assert_eq!(v.next_major().to_string(), "2.0.0");
    }

    #[test]
    fn test_version_compatibility() {
        let compat = VersionCompatibility::check(
            InterfaceVersion::parse("1.0.0").unwrap(),
            InterfaceVersion::parse("1.2.0").unwrap(),
        );
        assert!(compat.is_compatible());
        assert!(!compat.migration_required);
        assert_eq!(compat.breaking_changes, Vec::<String>::new());

        let compat = VersionCompatibility::check(
            InterfaceVersion::parse("1.0.0").unwrap(),
            InterfaceVersion::parse("2.0.0").unwrap(),
        );
        assert!(!compat.is_compatible());
        assert!(compat.migration_required);
        assert_ne!(compat.breaking_changes, Vec::<String>::new());
    }

    #[test]
    fn test_interface_version_registry() {
        let registry = InterfaceVersionRegistry::new()
            .add_supported(InterfaceVersion::parse("0.1.0").unwrap())
            .add_supported(InterfaceVersion::parse("0.2.0").unwrap())
            .add_deprecated(InterfaceVersion::parse("0.0.1").unwrap());

        assert!(registry.is_supported(&InterfaceVersion::parse("0.1.0").unwrap()));
        assert!(registry.is_supported(&InterfaceVersion::parse("0.2.0").unwrap()));
        assert!(!registry.is_supported(&InterfaceVersion::parse("1.0.0").unwrap()));
        assert!(registry.is_deprecated(&InterfaceVersion::parse("0.0.1").unwrap()));
        assert_eq!(registry.latest().to_string(), "0.2.0");
        assert_eq!(registry.minimum().to_string(), "0.1.0");
    }

    #[test]
    fn test_schema_version_conversion() {
        let iv = InterfaceVersion::parse("1.2.3").unwrap();
        let sv = iv.to_schema_version();
        assert_eq!(sv.major(), 1);
        assert_eq!(sv.minor(), 2);
        assert_eq!(sv.patch(), 3);

        let iv2 = InterfaceVersion::from_schema_version(sv);
        assert_eq!(iv, iv2);
    }

    #[test]
    fn test_serialization() {
        let v = InterfaceVersion::parse("1.2.3").unwrap();
        let json = serde_json::to_string(&v).unwrap();
        let deserialized: InterfaceVersion = serde_json::from_str(&json).unwrap();
        assert_eq!(v, deserialized);
    }
}
