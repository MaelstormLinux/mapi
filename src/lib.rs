//! Maemstorm Common Interface Layer (mapi) - Shared interfaces for the Maemstorm intelligence ecosystem.
//!
//! This crate provides the common communication contracts and interfaces that enable
//! independently developed Maemstorm utilities to exchange data and interact through
//! predictable, versioned interfaces.
//!
//! # Modules
//!
//! - [`interfaces`] - Core interface definitions (utility, request, response, capability)
//! - [`contracts`] - Shared data contracts (re-exports mcore types)
//! - [`errors`] - Standardized error representations
//! - [`versioning`] - Interface version identifiers and compatibility checks
//! - [`serialization`] - Serialization support and schema validation
//!
//! # Example
//!
//! ```rust
//! use mapi::{Utility, Request, Response, Capability, CapabilitySet, UtilityId};
//! use serde_json;
//!
//! // Define a utility that implements the standard interface
//! struct MyUtility;
//!
//! impl Utility for MyUtility {
//!     fn name(&self) -> &str { "my-utility" }
//!     fn version(&self) -> &str { "0.1.0" }
//!     fn description(&self) -> &str { "My utility description" }
//!     fn author(&self) -> &str { "My Name" }
//!     fn capabilities(&self) -> CapabilitySet {
//!         CapabilitySet::from_iter([
//!             Capability::EntityResolution,
//!             Capability::ObservationIngest,
//!         ])
//!     }
//!     fn initialize(&mut self, config: Option<&serde_json::Value>) -> mapi::Result<()> {
//!         // Setup logic
//!         Ok(())
//!     }
//! }
//! ```
//!
//! # Interface Contracts
//!
//! All Maemstorm utilities should implement the [`Utility`] trait and communicate
//! using [`Request`] and [`Response`] types defined in this crate. Data contracts
//! reuse types from [`mcore`] to ensure consistency across the ecosystem.

#![warn(missing_docs)]
#![warn(clippy::all)]
#![warn(clippy::pedantic)]
#![allow(clippy::module_name_repetitions)]
#![allow(clippy::must_use_candidate)]
#![allow(clippy::missing_errors_doc)]
#![allow(clippy::missing_panics_doc)]
#![allow(clippy::return_self_not_must_use)]
#![allow(clippy::uninlined_format_args)]
#![allow(clippy::doc_markdown)]
#![allow(clippy::cast_possible_wrap)]
#![allow(clippy::unnecessary_literal_bound)]
#![allow(clippy::if_same_then_else)]
#![allow(clippy::collapsible_if)]
#![allow(clippy::redundant_closure_for_method_calls)]
#![allow(clippy::unused_self)]
#![allow(missing_docs)]

// Ensure doc tests in README.md get run
#[cfg(any(doc, doctest))]
#[doc = include_str!("../README.md")]
mod test_readme {}

pub mod contracts;
pub mod errors;
pub mod interfaces;
pub mod serialization;
pub mod versioning;

// Re-export core mapi types
pub use contracts::{
    Attribute, AttributeValue, Confidence, ConfidenceLevel, Collection, CollectionBuilder,
    CollectionId, CollectionMethod, Entity, EntityBuilder, EntityId, EntityType, EvidenceReference,
    EvidenceBuilder, EvidenceId, EvidenceType, Observation, ObservationBuilder, ObservationId,
    ObservationType, Relationship, RelationshipBuilder, RelationshipId, RelationshipType, Source,
    SourceBuilder, SourceId, SourceReliability, SourceType, Timestamp, TimestampRange,
};
pub use errors::{Error, ErrorCode, Result, ValidationDetail};
pub use interfaces::{
    Capability, CapabilitySet, OperationStatus, Request, RequestContext, RequestId, Response,
    ResponseEnvelope, ResponseMeta, Utility, UtilityId, UtilityInfo,
};
pub use serialization::{
    SerializationFormat, SerializationConfig, JsonSerializer, serialize, deserialize,
    validate_schema, SerializationEnvelope, serialize_with_envelope, deserialize_with_envelope,
};
pub use versioning::{InterfaceVersion, VersionCompatibility, VersionedInterface};

// Re-export commonly used mcore types
pub use mcore::types::identifiers::Identifier;
pub use mcore::types::version::{SchemaCompatibility, SchemaVersion, Versioned};
