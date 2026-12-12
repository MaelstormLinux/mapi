//! Capability discovery and management.
//!
//! Capabilities represent the functional operations that a utility can perform.
//! They enable dynamic discovery and composition of utility functionality.

use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fmt;
use std::str::FromStr;

/// Standard capabilities that Maemstorm utilities may support.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Capability {
    /// Resolve entities to their canonical form.
    EntityResolution,
    /// Ingest observations about entities.
    ObservationIngest,
    /// Query entities by various criteria.
    EntityQuery,
    /// Create and manage relationships between entities.
    RelationshipManagement,
    /// Search and filter observations.
    ObservationSearch,
    /// Manage evidence references and integrity.
    EvidenceManagement,
    /// Manage sources and provenance.
    SourceManagement,
    /// Perform graph traversal and analysis.
    GraphTraversal,
    /// Export data in various formats.
    DataExport,
    /// Import data from various formats.
    DataImport,
    /// Perform enrichment of entities.
    EntityEnrichment,
    /// Correlate observations across sources.
    ObservationCorrelation,
    /// Manage investigation workspaces.
    InvestigationManagement,
    /// Execute analytical queries.
    AnalyticalQuery,
    /// Custom/extensible capability.
    Custom,
}

impl fmt::Display for Capability {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Capability::EntityResolution => "entity_resolution",
            Capability::ObservationIngest => "observation_ingest",
            Capability::EntityQuery => "entity_query",
            Capability::RelationshipManagement => "relationship_management",
            Capability::ObservationSearch => "observation_search",
            Capability::EvidenceManagement => "evidence_management",
            Capability::SourceManagement => "source_management",
            Capability::GraphTraversal => "graph_traversal",
            Capability::DataExport => "data_export",
            Capability::DataImport => "data_import",
            Capability::EntityEnrichment => "entity_enrichment",
            Capability::ObservationCorrelation => "observation_correlation",
            Capability::InvestigationManagement => "investigation_management",
            Capability::AnalyticalQuery => "analytical_query",
            Capability::Custom => "custom",
        };
        write!(f, "{}", s)
    }
}

impl std::str::FromStr for Capability {
    type Err = crate::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "entity_resolution" => Ok(Capability::EntityResolution),
            "observation_ingest" => Ok(Capability::ObservationIngest),
            "entity_query" => Ok(Capability::EntityQuery),
            "relationship_management" => Ok(Capability::RelationshipManagement),
            "observation_search" => Ok(Capability::ObservationSearch),
            "evidence_management" => Ok(Capability::EvidenceManagement),
            "source_management" => Ok(Capability::SourceManagement),
            "graph_traversal" => Ok(Capability::GraphTraversal),
            "data_export" => Ok(Capability::DataExport),
            "data_import" => Ok(Capability::DataImport),
            "entity_enrichment" => Ok(Capability::EntityEnrichment),
            "observation_correlation" => Ok(Capability::ObservationCorrelation),
            "investigation_management" => Ok(Capability::InvestigationManagement),
            "analytical_query" => Ok(Capability::AnalyticalQuery),
            "custom" => Ok(Capability::Custom),
            _ => Err(crate::Error::capability_not_available(format!(
                "unknown capability: {}",
                s
            ))),
        }
    }
}

/// A set of capabilities for efficient storage and lookup.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct CapabilitySet(HashSet<Capability>);

impl CapabilitySet {
    /// Create an empty capability set.
    pub fn new() -> Self {
        Self(HashSet::new())
    }

    /// Create from an iterator of capabilities.
    pub fn from_iter<I: IntoIterator<Item = Capability>>(iter: I) -> Self {
        Self(iter.into_iter().collect())
    }

    /// Check if a capability is present.
    pub fn contains(&self, capability: Capability) -> bool {
        self.0.contains(&capability)
    }

    /// Add a capability.
    pub fn insert(&mut self, capability: Capability) -> bool {
        self.0.insert(capability)
    }

    /// Remove a capability.
    pub fn remove(&mut self, capability: Capability) -> bool {
        self.0.remove(&capability)
    }

    /// Get the number of capabilities.
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Check if the set is empty.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Iterate over capabilities.
    pub fn iter(&self) -> impl Iterator<Item = &Capability> {
        self.0.iter()
    }

    /// Union with another capability set.
    pub fn union(&self, other: &CapabilitySet) -> CapabilitySet {
        CapabilitySet(self.0.union(&other.0).copied().collect())
    }

    /// Intersection with another capability set.
    pub fn intersection(&self, other: &CapabilitySet) -> CapabilitySet {
        CapabilitySet(self.0.intersection(&other.0).copied().collect())
    }

    /// Difference with another capability set.
    pub fn difference(&self, other: &CapabilitySet) -> CapabilitySet {
        CapabilitySet(self.0.difference(&other.0).copied().collect())
    }

    /// Check if this set is a subset of another.
    pub fn is_subset(&self, other: &CapabilitySet) -> bool {
        self.0.is_subset(&other.0)
    }

    /// Check if this set is a superset of another.
    pub fn is_superset(&self, other: &CapabilitySet) -> bool {
        self.0.is_superset(&other.0)
    }

    /// Check if this set has any overlap with another.
    pub fn overlaps(&self, other: &CapabilitySet) -> bool {
        self.0.iter().any(|c| other.0.contains(c))
    }
}

impl FromIterator<Capability> for CapabilitySet {
    fn from_iter<I: IntoIterator<Item = Capability>>(iter: I) -> Self {
        Self(iter.into_iter().collect())
    }
}

impl IntoIterator for CapabilitySet {
    type Item = Capability;
    type IntoIter = std::collections::hash_set::IntoIter<Capability>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

impl<'a> IntoIterator for &'a CapabilitySet {
    type Item = &'a Capability;
    type IntoIter = std::collections::hash_set::Iter<'a, Capability>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}

impl fmt::Display for CapabilitySet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut caps: Vec<String> = self.0.iter().map(|c| c.to_string()).collect();
        caps.sort();
        write!(f, "[{}]", caps.join(", "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    #[test]
    fn test_capability_display() {
        assert_eq!(Capability::EntityResolution.to_string(), "entity_resolution");
        assert_eq!(Capability::Custom.to_string(), "custom");
    }

    #[test]
    fn test_capability_from_str() {
        assert_eq!(
            Capability::from_str("entity_resolution").unwrap(),
            Capability::EntityResolution
        );
        assert_eq!(
            Capability::from_str("observation_ingest").unwrap(),
            Capability::ObservationIngest
        );
        assert!(Capability::from_str("unknown").is_err());
    }

    #[test]
    fn test_capability_set() {
        let mut set = CapabilitySet::new();
        set.insert(Capability::EntityResolution);
        set.insert(Capability::ObservationIngest);

        assert!(set.contains(Capability::EntityResolution));
        assert!(!set.contains(Capability::GraphTraversal));
        assert_eq!(set.len(), 2);
    }

    #[test]
    fn test_capability_set_operations() {
        let set1 = CapabilitySet::from_iter([
            Capability::EntityResolution,
            Capability::ObservationIngest,
        ]);
        let set2 = CapabilitySet::from_iter([
            Capability::ObservationIngest,
            Capability::GraphTraversal,
        ]);

        let union = set1.union(&set2);
        assert_eq!(union.len(), 3);

        let intersection = set1.intersection(&set2);
        assert_eq!(intersection.len(), 1);
        assert!(intersection.contains(Capability::ObservationIngest));

        let diff = set1.difference(&set2);
        assert_eq!(diff.len(), 1);
        assert!(diff.contains(Capability::EntityResolution));
    }

    #[test]
    fn test_capability_set_subset() {
        let set1 = CapabilitySet::from_iter([Capability::EntityResolution]);
        let set2 = CapabilitySet::from_iter([
            Capability::EntityResolution,
            Capability::ObservationIngest,
        ]);

        assert!(set1.is_subset(&set2));
        assert!(set2.is_superset(&set1));
        assert!(!set2.is_subset(&set1));
    }

    #[test]
    fn test_capability_set_overlaps() {
        let set1 = CapabilitySet::from_iter([Capability::EntityResolution]);
        let set2 = CapabilitySet::from_iter([Capability::ObservationIngest]);
        let set3 = CapabilitySet::from_iter([Capability::EntityResolution]);

        assert!(!set1.overlaps(&set2));
        assert!(set1.overlaps(&set3));
    }
}