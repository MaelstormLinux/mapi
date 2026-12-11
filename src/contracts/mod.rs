//! Shared data contracts for Maemstorm utilities.
//!
//! This module re-exports all core data types from `mcore` to provide
//! a unified contract layer. Utilities should use these types for all
//! data exchange to ensure consistency across the ecosystem.
//!
//! # Re-exported Types
//!
//! - **Identifiers**: `EntityId`, `RelationshipId`, `ObservationId`, `SourceId`, `EvidenceId`, `InvestigationId`, `CollectionId`
//! - **Core Types**: `Entity`, `Relationship`, `Observation`, `EvidenceReference`, `Source`
//! - **Enums**: `EntityType`, `RelationshipType`, `ObservationType`, `EvidenceType`, `SourceType`, `SourceReliability`
//! - **Attributes**: `Attribute`, `AttributeValue`
//! - **Provenance**: `Confidence`, `ConfidenceLevel`, `Collection`, `CollectionMethod`
//! - **Time**: `Timestamp`, `TimestampRange`
//! - **Builders**: `EntityBuilder`, `RelationshipBuilder`, `ObservationBuilder`, `EvidenceBuilder`, `SourceBuilder`, `CollectionBuilder`

// Re-export all mcore types that form the data contracts
pub use mcore::{
    // Identifiers
    types::identifiers::{
        CollectionId, EntityId, EvidenceId, Identifier, InvestigationId, ObservationId,
        RelationshipId, SourceId,
    },
    // Intelligence types
    intelligence::attribute::{Attribute, AttributeBuilder, AttributeValue},
    intelligence::entity::{Entity, EntityBuilder, EntityType},
    intelligence::observation::{Observation, ObservationBuilder, ObservationType},
    intelligence::relationship::{Relationship, RelationshipBuilder, RelationshipType},
    // Provenance types
    provenance::collection::{Collection, CollectionBuilder, CollectionMethod},
    provenance::confidence::{Confidence, ConfidenceBuilder, ConfidenceLevel},
    provenance::source::{Source, SourceBuilder, SourceReliability, SourceType},
    // Evidence types
    evidence::reference::{EvidenceBuilder, EvidenceReference, EvidenceType},
    evidence::integrity::{HashAlgorithm, IntegrityHash, verify_integrity},
    // Time types
    types::timestamps::{Timestamp, TimestampRange},
    // Versioning types
    types::version::{SchemaCompatibility, SchemaVersion, Versioned},
    // Serialization
    serialization::schema::{Schema, SchemaRegistry},
    // Utilities
    utilities::normalization::{
        Normalization, NormalizedValue, normalize_domain, normalize_email, normalize_ip,
        normalize_string, normalize_url,
    },
    utilities::validation::{
        ValidationError, ValidationResult, validate_domain, validate_email, validate_entity,
        validate_hash, validate_identifier, validate_ip, validate_source, validate_timestamp,
        validate_url,
    },
    // Error types
    error::{Error as McoreError, Result as McoreResult},
};

/// Contract version information.
pub const CONTRACT_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Supported contract versions.
pub const SUPPORTED_CONTRACT_VERSIONS: &[&str] = &["0.1.0"];

/// Check if a contract version is supported.
pub fn is_supported_contract_version(version: &str) -> bool {
    SUPPORTED_CONTRACT_VERSIONS.contains(&version)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_contract_version() {
        assert!(!CONTRACT_VERSION.is_empty());
        assert!(is_supported_contract_version(CONTRACT_VERSION));
    }

    #[test]
    fn test_entity_creation() {
        let entity = Entity::builder()
            .entity_type(EntityType::Domain)
            .name("example.org")
            .build()
            .unwrap();
        assert_eq!(entity.entity_type(), EntityType::Domain);
        assert_eq!(entity.name(), "example.org");
    }

    #[test]
    fn test_observation_creation() {
        let entity_id = EntityId::new();
        let source_id = SourceId::new();
        let observation = Observation::builder()
            .observation_type(ObservationType::DnsResolution)
            .subject_entity_id(entity_id)
            .observed_value(serde_json::json!({"ip": "192.0.2.1"}))
            .unwrap()
            .source_id(source_id)
            .build()
            .unwrap();
        assert_eq!(observation.observation_type(), ObservationType::DnsResolution);
        assert_eq!(observation.subject_entity_id(), &entity_id);
    }

    #[test]
    fn test_relationship_creation() {
        let source_entity = EntityId::new();
        let target_entity = EntityId::new();
        let relationship = Relationship::builder()
            .relationship_type(RelationshipType::ResolvesTo)
            .source_entity_id(source_entity)
            .target_entity_id(target_entity)
            .build()
            .unwrap();
        assert_eq!(relationship.relationship_type(), RelationshipType::ResolvesTo);
    }
}