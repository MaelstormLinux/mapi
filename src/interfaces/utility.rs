//! Utility identification and registration interface.
//!
//! All Maemstorm utilities must implement the [`Utility`] trait to participate
//! in the ecosystem. This provides standardized identification, versioning,
//! and capability discovery.

use crate::interfaces::capability::CapabilitySet;
use crate::versioning::InterfaceVersion;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

/// Unique identifier for a utility.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct UtilityId(Uuid);

impl UtilityId {
    /// Create a new utility ID.
    pub fn new() -> Self {
        Self(Uuid::now_v7())
    }

    /// Create from a raw UUID.
    pub fn from_uuid(uuid: Uuid) -> Self {
        Self(uuid)
    }

    /// Get the underlying UUID.
    pub fn as_uuid(&self) -> Uuid {
        self.0
    }
}

impl Default for UtilityId {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Display for UtilityId {
    fn fmt(
        &self,
        f: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::str::FromStr for UtilityId {
    type Err = uuid::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(Uuid::parse_str(s)?))
    }
}

/// Information about a utility for registration and discovery.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UtilityInfo {
    /// Unique utility identifier.
    pub id: UtilityId,
    /// Human-readable utility name.
    pub name: String,
    /// Utility version (semantic versioning).
    pub version: String,
    /// Interface version this utility implements.
    pub interface_version: InterfaceVersion,
    /// Short description of the utility's purpose.
    pub description: String,
    /// Author or organization.
    pub author: String,
    /// Supported capabilities.
    pub capabilities: CapabilitySet,
    /// Configuration schema (JSON Schema).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub config_schema: Option<serde_json::Value>,
    /// Additional metadata.
    #[serde(default)]
    pub metadata: HashMap<String, serde_json::Value>,
}

impl UtilityInfo {
    /// Create a new utility info.
    pub fn new(
        name: impl Into<String>,
        version: impl Into<String>,
        interface_version: InterfaceVersion,
        description: impl Into<String>,
        author: impl Into<String>,
    ) -> Self {
        Self {
            id: UtilityId::new(),
            name: name.into(),
            version: version.into(),
            interface_version,
            description: description.into(),
            author: author.into(),
            capabilities: CapabilitySet::default(),
            config_schema: None,
            metadata: HashMap::new(),
        }
    }

    /// Set the capabilities.
    pub fn with_capabilities(
        mut self,
        capabilities: CapabilitySet,
    ) -> Self {
        self.capabilities = capabilities;
        self
    }

    /// Set the configuration schema.
    pub fn with_config_schema(
        mut self,
        schema: serde_json::Value,
    ) -> Self {
        self.config_schema = Some(schema);
        self
    }

    /// Add metadata.
    pub fn with_metadata(
        mut self,
        key: impl Into<String>,
        value: serde_json::Value,
    ) -> Self {
        self.metadata.insert(key.into(), value);
        self
    }
}

/// Trait that all Maemstorm utilities must implement.
///
/// This trait defines the standard interface for utility identification,
/// versioning, and capability discovery. Utilities implement this trait
/// to participate in the Maemstorm ecosystem.
pub trait Utility: Send + Sync {
    /// Get the utility's unique identifier.
    fn id(&self) -> UtilityId {
        UtilityId::new()
    }

    /// Get the utility's human-readable name.
    fn name(&self) -> &str;

    /// Get the utility's version string (semantic versioning).
    fn version(&self) -> &str;

    /// Get the interface version this utility implements.
    fn interface_version(&self) -> InterfaceVersion {
        InterfaceVersion::CURRENT
    }

    /// Get a short description of the utility's purpose.
    fn description(&self) -> &str;

    /// Get the utility's author or organization.
    fn author(&self) -> &str;

    /// Get the set of capabilities this utility supports.
    fn capabilities(&self) -> CapabilitySet;

    /// Get the utility's configuration schema (JSON Schema).
    fn config_schema(&self) -> Option<&serde_json::Value> {
        None
    }

    /// Get additional metadata.
    fn metadata(&self) -> HashMap<String, serde_json::Value> {
        HashMap::new()
    }

    /// Get complete utility information for registration.
    fn info(&self) -> UtilityInfo {
        let mut info = UtilityInfo::new(
            self.name(),
            self.version(),
            self.interface_version(),
            self.description(),
            self.author(),
        )
        .with_capabilities(self.capabilities());

        for (key, value) in self.metadata() {
            info = info.with_metadata(key, value);
        }

        if let Some(schema) = self.config_schema() {
            info = info.with_config_schema(schema.clone());
        }

        info
    }

    /// Initialize the utility with configuration.
    ///
    /// Called once when the utility is loaded. The configuration
    /// should conform to the schema returned by `config_schema()`.
    fn initialize(
        &mut self,
        _config: Option<&serde_json::Value>,
    ) -> crate::Result<()> {
        Ok(())
    }

    /// Shutdown the utility gracefully.
    ///
    /// Called when the utility is being unloaded. Should clean up
    /// any resources and persist state if needed.
    fn shutdown(&mut self) -> crate::Result<()> {
        Ok(())
    }

    /// Health check endpoint.
    ///
    /// Returns true if the utility is healthy and ready to accept requests.
    fn health_check(&self) -> bool {
        true
    }
}

/// Blanket implementation for types that implement Utility.
impl<T: Utility + ?Sized> Utility for Box<T> {
    fn id(&self) -> UtilityId {
        (**self).id()
    }
    fn name(&self) -> &str {
        (**self).name()
    }
    fn version(&self) -> &str {
        (**self).version()
    }
    fn interface_version(&self) -> InterfaceVersion {
        (**self).interface_version()
    }
    fn description(&self) -> &str {
        (**self).description()
    }
    fn author(&self) -> &str {
        (**self).author()
    }
    fn capabilities(&self) -> CapabilitySet {
        (**self).capabilities()
    }
    fn config_schema(&self) -> Option<&serde_json::Value> {
        (**self).config_schema()
    }
    fn metadata(&self) -> HashMap<String, serde_json::Value> {
        (**self).metadata()
    }
    fn info(&self) -> UtilityInfo {
        (**self).info()
    }
    fn initialize(
        &mut self,
        config: Option<&serde_json::Value>,
    ) -> crate::Result<()> {
        (**self).initialize(config)
    }
    fn shutdown(&mut self) -> crate::Result<()> {
        (**self).shutdown()
    }
    fn health_check(&self) -> bool {
        (**self).health_check()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::interfaces::capability::Capability;

    struct TestUtility;

    impl Utility for TestUtility {
        fn name(&self) -> &str {
            "test-utility"
        }
        fn version(&self) -> &str {
            "0.1.0"
        }
        fn description(&self) -> &str {
            "A test utility"
        }
        fn author(&self) -> &str {
            "Test Author"
        }
        fn capabilities(&self) -> CapabilitySet {
            CapabilitySet::from_iter([Capability::EntityResolution, Capability::ObservationIngest])
        }
    }

    #[test]
    fn test_utility_id() {
        let id = UtilityId::new();
        let id2 = UtilityId::new();
        assert_ne!(id, id2);
    }

    #[test]
    fn test_utility_info() {
        let utility = TestUtility;
        let info = utility.info();
        assert_eq!(info.name, "test-utility");
        assert_eq!(info.version, "0.1.0");
        assert!(info.capabilities.contains(Capability::EntityResolution));
        assert!(info.capabilities.contains(Capability::ObservationIngest));
    }

    #[test]
    fn test_utility_health_check() {
        let utility = TestUtility;
        assert!(utility.health_check());
    }
}
