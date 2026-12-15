//! Response and response metadata definitions.
//!
//! Standardized response structures for communication between utilities.

use crate::contracts::{
    ConfidenceLevel, Entity, EntityId, EntityType, EvidenceId, EvidenceOperationResult,
    EvidenceReference, Identifier, ImportSource, InvestigationId, InvestigationOperationResult,
    InvestigationSummary, Observation, ObservationId, ObservationType, Relationship,
    RelationshipId, RelationshipType, SchemaVersion, Source, SourceId, SourceOperationResult,
    Timestamp,
};
use crate::interfaces::capability::Capability;
use crate::interfaces::request::RequestId;
use crate::serialization::SerializationFormat;
use crate::versioning::InterfaceVersion;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

/// Operation status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OperationStatus {
    /// Operation completed successfully.
    Success,
    /// Operation failed.
    Failure,
    /// Operation is in progress (async).
    InProgress,
    /// Operation was accepted for async processing.
    Accepted,
    /// Operation partially succeeded.
    PartialSuccess,
    /// Operation was cancelled.
    Cancelled,
    /// Operation timed out.
    Timeout,
    /// Operation is not supported.
    NotSupported,
}

impl std::fmt::Display for OperationStatus {
    fn fmt(
        &self,
        f: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        let s = match self {
            OperationStatus::Success => "success",
            OperationStatus::Failure => "failure",
            OperationStatus::InProgress => "in_progress",
            OperationStatus::Accepted => "accepted",
            OperationStatus::PartialSuccess => "partial_success",
            OperationStatus::Cancelled => "cancelled",
            OperationStatus::Timeout => "timeout",
            OperationStatus::NotSupported => "not_supported",
        };
        write!(f, "{}", s)
    }
}

/// Response metadata.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ResponseMeta {
    /// Response identifier.
    pub response_id: Uuid,
    /// Corresponding request ID.
    pub request_id: crate::interfaces::request::RequestId,
    /// Interface version used for this response.
    pub interface_version: InterfaceVersion,
    /// Operation status.
    pub status: OperationStatus,
    /// Response timestamp.
    pub timestamp: Timestamp,
    /// Processing time in milliseconds.
    #[serde(default)]
    pub processing_time_ms: u64,
    /// Capability that handled this request.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub handled_by_capability: Option<Capability>,
    /// Utility ID that generated this response.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub responder_utility_id: Option<crate::interfaces::utility::UtilityId>,
    /// Additional metadata.
    #[serde(default)]
    pub metadata: HashMap<String, serde_json::Value>,
}

impl ResponseMeta {
    /// Create a new response metadata.
    pub fn new(
        request_id: crate::interfaces::request::RequestId,
        status: OperationStatus,
    ) -> Self {
        Self {
            response_id: Uuid::now_v7(),
            request_id,
            interface_version: InterfaceVersion::CURRENT,
            status,
            timestamp: Timestamp::now(),
            processing_time_ms: 0,
            handled_by_capability: None,
            responder_utility_id: None,
            metadata: HashMap::new(),
        }
    }

    /// Create a success response metadata.
    pub fn success(request_id: crate::interfaces::request::RequestId) -> Self {
        Self::new(request_id, OperationStatus::Success)
    }

    /// Create a failure response metadata.
    pub fn failure(request_id: crate::interfaces::request::RequestId) -> Self {
        Self::new(request_id, OperationStatus::Failure)
    }

    /// Set the processing time.
    pub fn with_processing_time(
        mut self,
        ms: u64,
    ) -> Self {
        self.processing_time_ms = ms;
        self
    }

    /// Set the capability that handled the request.
    pub fn with_capability(
        mut self,
        capability: Capability,
    ) -> Self {
        self.handled_by_capability = Some(capability);
        self
    }

    /// Set the responder utility ID.
    pub fn with_responder(
        mut self,
        utility_id: crate::interfaces::utility::UtilityId,
    ) -> Self {
        self.responder_utility_id = Some(utility_id);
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

    /// Check if the response indicates success.
    pub fn is_success(&self) -> bool {
        self.status == OperationStatus::Success
    }

    /// Check if the response indicates failure.
    pub fn is_failure(&self) -> bool {
        self.status == OperationStatus::Failure
    }
}

impl Default for ResponseMeta {
    fn default() -> Self {
        Self::success(crate::interfaces::request::RequestId::new())
    }
}

/// Standard response types for utility communication.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Response {
    /// Ping response.
    Pong {
        /// Server time.
        server_time: Timestamp,
    },
    /// Entity resolution result.
    EntityResolved {
        /// Resolved entity.
        entity: Entity,
        /// Whether this was a new entity.
        #[serde(default)]
        created: bool,
    },
    /// Entity query results.
    Entities {
        /// Matching entities.
        entities: Vec<Entity>,
        /// Total count (for pagination).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        total_count: Option<usize>,
        /// Whether there are more results.
        #[serde(default)]
        has_more: bool,
    },
    /// Entity upsert result.
    EntityUpserted {
        /// The upserted entity.
        entity: Entity,
        /// Whether this was a new entity.
        #[serde(default)]
        created: bool,
    },
    /// Entity deletion result.
    EntityDeleted {
        /// Deleted entity ID.
        entity_id: EntityId,
    },
    /// Observation ingest result.
    ObservationIngested {
        /// The ingested observation.
        observation: Observation,
    },
    /// Observation search results.
    Observations {
        /// Matching observations.
        observations: Vec<Observation>,
        /// Total count (for pagination).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        total_count: Option<usize>,
        /// Whether there are more results.
        #[serde(default)]
        has_more: bool,
    },
    /// Relationship upsert result.
    RelationshipUpserted {
        /// The upserted relationship.
        relationship: Relationship,
        /// Whether this was a new relationship.
        #[serde(default)]
        created: bool,
    },
    /// Relationship deletion result.
    RelationshipDeleted {
        /// Deleted relationship ID.
        relationship_id: RelationshipId,
    },
    /// Graph traversal result.
    GraphTraversal {
        /// Visited entities.
        entities: Vec<Entity>,
        /// Traversed relationships.
        relationships: Vec<Relationship>,
        /// Whether traversal was truncated.
        #[serde(default)]
        truncated: bool,
    },
    /// Data export result.
    DataExported {
        /// Export format.
        format: SerializationFormat,
        /// Exported data (if inline).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        data: Option<serde_json::Value>,
        /// Output path (if written to file).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        output_path: Option<String>,
        /// Number of entities exported.
        entity_count: usize,
        /// Number of relationships exported.
        relationship_count: usize,
        /// Number of observations exported.
        observation_count: usize,
    },
    /// Data import result.
    DataImported {
        /// Number of entities imported.
        entities_imported: usize,
        /// Number of relationships imported.
        relationships_imported: usize,
        /// Number of observations imported.
        observations_imported: usize,
        /// Number of conflicts encountered.
        #[serde(default)]
        conflicts: usize,
        /// Import errors.
        #[serde(default)]
        errors: Vec<String>,
    },
    /// Entity enrichment result.
    EntityEnriched {
        /// Enriched entity.
        entity: Entity,
        /// Number of new attributes added.
        attributes_added: usize,
        /// Enrichment sources used.
        #[serde(default)]
        sources_used: Vec<String>,
    },
    /// Correlation result.
    Correlations {
        /// Correlated observation groups.
        groups: Vec<CorrelationGroup>,
    },
    /// Evidence management result.
    EvidenceResult {
        /// Operation performed.
        operation: EvidenceOperationResult,
    },
    /// Source management result.
    SourceResult {
        /// Operation performed.
        operation: SourceOperationResult,
    },
    /// Investigation management result.
    InvestigationResult {
        /// Operation performed.
        operation: InvestigationOperationResult,
    },
    /// Analytical query result.
    AnalyticalResult {
        /// Query name.
        query_name: String,
        /// Result data.
        data: serde_json::Value,
        /// Execution time in milliseconds.
        execution_time_ms: u64,
    },
    /// Custom response for extensibility.
    Custom {
        /// Custom operation name.
        operation: String,
        /// Custom payload.
        payload: serde_json::Value,
    },
    /// Error response.
    Error {
        /// Error code.
        code: crate::errors::ErrorCode,
        /// Human-readable message.
        message: String,
        /// Additional error details.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        details: Option<serde_json::Value>,
        /// Whether the error is retryable.
        #[serde(default)]
        retryable: bool,
    },
}

/// Correlation group.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CorrelationGroup {
    /// Group identifier.
    pub group_id: Uuid,
    /// Correlated observations.
    pub observations: Vec<Observation>,
    /// Entities involved.
    pub entities: Vec<Entity>,
    /// Similarity score.
    pub similarity_score: f64,
    /// Correlation type.
    pub correlation_type: CorrelationType,
}

/// Correlation type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CorrelationType {
    /// Temporal correlation.
    Temporal,
    /// Attribute-based correlation.
    Attribute,
    /// Network-based correlation.
    Network,
    /// Behavioral correlation.
    Behavioral,
    /// Custom correlation.
    Custom,
}

/// Evidence operation result.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum EvidenceOperationResult {
    /// Evidence created.
    Created(EvidenceReference),
    /// Evidence retrieved.
    Retrieved(EvidenceReference),
    /// Verification result.
    Verified { evidence_id: EvidenceId, valid: bool },
    /// Evidence list.
    List { evidence: Vec<EvidenceReference>, total_count: usize, has_more: bool },
    /// Evidence deleted.
    Deleted { evidence_id: EvidenceId },
}

/// Source operation result.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum SourceOperationResult {
    /// Source created.
    Created(Source),
    /// Source retrieved.
    Retrieved(Source),
    /// Source updated.
    Updated(Source),
    /// Source list.
    List { sources: Vec<Source>, total_count: usize, has_more: bool },
    /// Source deleted.
    Deleted { source_id: SourceId },
}

/// Investigation operation result.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum InvestigationOperationResult {
    /// Investigation created.
    Created { investigation_id: InvestigationId, name: String },
    /// Investigation retrieved.
    Retrieved { investigation_id: InvestigationId, name: String, description: Option<String> },
    /// Investigation updated.
    Updated { investigation_id: InvestigationId },
    /// Investigation list.
    List { investigations: Vec<InvestigationSummary>, total_count: usize, has_more: bool },
    /// Investigation deleted.
    Deleted { investigation_id: InvestigationId },
    /// Entity added to investigation.
    EntityAdded { investigation_id: InvestigationId, entity_id: EntityId },
    /// Entity removed from investigation.
    EntityRemoved { investigation_id: InvestigationId, entity_id: EntityId },
}

/// Investigation summary.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InvestigationSummary {
    /// Investigation ID.
    pub investigation_id: InvestigationId,
    /// Investigation name.
    pub name: String,
    /// Description.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Entity count.
    pub entity_count: usize,
    /// Creation timestamp.
    pub created_at: Timestamp,
    /// Last update timestamp.
    pub updated_at: Timestamp,
}

/// Get the response type as a string (standalone function to avoid lifetime issues).
fn response_type_ref(resp: &Response) -> String {
    match resp {
        Response::Pong { .. } => "pong".to_string(),
        Response::EntityResolved { .. } => "entity_resolved".to_string(),
        Response::Entities { .. } => "entities".to_string(),
        Response::EntityUpserted { .. } => "entity_upserted".to_string(),
        Response::EntityDeleted { .. } => "entity_deleted".to_string(),
        Response::ObservationIngested { .. } => "observation_ingested".to_string(),
        Response::Observations { .. } => "observations".to_string(),
        Response::RelationshipUpserted { .. } => "relationship_upserted".to_string(),
        Response::RelationshipDeleted { .. } => "relationship_deleted".to_string(),
        Response::GraphTraversal { .. } => "graph_traversal".to_string(),
        Response::DataExported { .. } => "data_exported".to_string(),
        Response::DataImported { .. } => "data_imported".to_string(),
        Response::EntityEnriched { .. } => "entity_enriched".to_string(),
        Response::Correlations { .. } => "correlations".to_string(),
        Response::EvidenceResult { .. } => "evidence_result".to_string(),
        Response::SourceResult { .. } => "source_result".to_string(),
        Response::InvestigationResult { .. } => "investigation_result".to_string(),
        Response::AnalyticalResult { .. } => "analytical_result".to_string(),
        Response::Custom { operation, .. } => operation.clone(),
        Response::Error { .. } => "error".to_string(),
    }
}

impl Response {
    /// Get the response type as a string.
    pub fn response_type(&self) -> String {
        response_type_ref(self)
    }

    /// Check if this response indicates success.
    pub fn is_success(&self) -> bool {
        !matches!(self, Response::Error { .. })
    }
}

/// Wrapper for a complete response with metadata.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ResponseEnvelope {
    /// Response metadata.
    pub meta: ResponseMeta,
    /// Response payload.
    pub payload: Response,
}

impl ResponseEnvelope {
    /// Create a new response envelope.
    pub fn new(
        meta: ResponseMeta,
        payload: Response,
    ) -> Self {
        Self { meta, payload }
    }

    /// Create a success response envelope.
    pub fn success(
        request_id: crate::interfaces::request::RequestId,
        payload: Response,
    ) -> Self {
        Self::new(ResponseMeta::success(request_id), payload)
    }

    /// Create an error response envelope.
    pub fn error(
        request_id: crate::interfaces::request::RequestId,
        error: &crate::Error,
    ) -> Self {
        let (code, message, details, retryable) = error.to_response_parts();
        Self::new(
            ResponseMeta::failure(request_id),
            Response::Error { code, message, details, retryable },
        )
    }

    /// Check if the response was successful.
    pub fn is_success(&self) -> bool {
        self.meta.is_success() && self.payload.is_success()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_operation_status_display() {
        assert_eq!(OperationStatus::Success.to_string(), "success");
        assert_eq!(OperationStatus::Failure.to_string(), "failure");
        assert_eq!(OperationStatus::NotSupported.to_string(), "not_supported");
    }

    #[test]
    fn test_response_meta() {
        let req_id = crate::interfaces::request::RequestId::new();
        let meta = ResponseMeta::success(req_id)
            .with_processing_time(100)
            .with_capability(Capability::EntityResolution);
        assert_eq!(meta.status, OperationStatus::Success);
        assert_eq!(meta.processing_time_ms, 100);
        assert_eq!(meta.handled_by_capability, Some(Capability::EntityResolution));
        assert!(meta.is_success());
    }

    #[test]
    fn test_response_type() {
        let resp = Response::Pong { server_time: Timestamp::now() };
        assert_eq!(resp.response_type(), "pong");

        let resp = Response::Entities { entities: vec![], total_count: None, has_more: false };
        assert_eq!(resp.response_type(), "entities");
    }

    #[test]
    fn test_response_is_success() {
        let resp = Response::Pong { server_time: Timestamp::now() };
        assert!(resp.is_success());

        let resp = Response::Error {
            code: crate::errors::ErrorCode::InvalidRequest,
            message: "test".to_string(),
            details: None,
            retryable: false,
        };
        assert!(!resp.is_success());
    }

    #[test]
    fn test_response_envelope() {
        let req_id = crate::interfaces::request::RequestId::new();
        let envelope =
            ResponseEnvelope::success(req_id, Response::Pong { server_time: Timestamp::now() });
        assert!(envelope.is_success());
        assert_eq!(envelope.payload.response_type(), "pong");
    }

    #[test]
    fn test_serialization() {
        let resp = Response::Pong { server_time: Timestamp::now() };
        let json = serde_json::to_string(&resp).unwrap();
        let deserialized: Response = serde_json::from_str(&json).unwrap();
        assert_eq!(resp, deserialized);
    }
}
