//! Request and request context definitions.
//!
//! Standardized request structures for communication between utilities.

use crate::contracts::{
    ConfidenceLevel, Entity, EntityId, EntityQuery, EntityType, EvidenceId, EvidenceOperation,
    EvidenceReference, Identifier, ImportSource, InvestigationId, InvestigationOperation,
    Observation, ObservationId, ObservationQuery, ObservationType, Relationship, RelationshipId,
    RelationshipType, SchemaVersion, Source, SourceId, SourceOperation, Timestamp, TimestampRange,
};
use crate::interfaces::capability::Capability;
use crate::serialization::SerializationFormat;
use crate::versioning::InterfaceVersion;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

/// Unique identifier for a request.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct RequestId(Uuid);

impl RequestId {
    /// Create a new request ID.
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

impl Default for RequestId {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Display for RequestId {
    fn fmt(
        &self,
        f: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::str::FromStr for RequestId {
    type Err = uuid::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(Uuid::parse_str(s)?))
    }
}

/// Request context containing metadata about the request.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RequestContext {
    /// Request identifier.
    pub request_id: RequestId,
    /// Interface version used for this request.
    pub interface_version: InterfaceVersion,
    /// Originating utility ID.
    pub source_utility_id: Option<crate::interfaces::utility::UtilityId>,
    /// Target utility ID (if routed).
    pub target_utility_id: Option<crate::interfaces::utility::UtilityId>,
    /// Required capability for this request.
    pub required_capability: Option<Capability>,
    /// Request timestamp.
    pub timestamp: Timestamp,
    /// Timeout in milliseconds.
    #[serde(default = "default_timeout")]
    pub timeout_ms: u64,
    /// Priority level (0 = normal, higher = more urgent).
    #[serde(default)]
    pub priority: u8,
    /// Correlation ID for tracing related requests.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub correlation_id: Option<String>,
    /// Additional context metadata.
    #[serde(default)]
    pub metadata: HashMap<String, serde_json::Value>,
}

fn default_timeout() -> u64 {
    30000 // 30 seconds default
}

impl RequestContext {
    /// Create a new request context.
    pub fn new() -> Self {
        Self {
            request_id: RequestId::new(),
            interface_version: InterfaceVersion::CURRENT,
            source_utility_id: None,
            target_utility_id: None,
            required_capability: None,
            timestamp: Timestamp::now(),
            timeout_ms: default_timeout(),
            priority: 0,
            correlation_id: None,
            metadata: HashMap::new(),
        }
    }

    /// Set the source utility ID.
    pub fn with_source(
        mut self,
        source: crate::interfaces::utility::UtilityId,
    ) -> Self {
        self.source_utility_id = Some(source);
        self
    }

    /// Set the target utility ID.
    pub fn with_target(
        mut self,
        target: crate::interfaces::utility::UtilityId,
    ) -> Self {
        self.target_utility_id = Some(target);
        self
    }

    /// Set the required capability.
    pub fn with_capability(
        mut self,
        capability: Capability,
    ) -> Self {
        self.required_capability = Some(capability);
        self
    }

    /// Set the timeout.
    pub fn with_timeout(
        mut self,
        timeout_ms: u64,
    ) -> Self {
        self.timeout_ms = timeout_ms;
        self
    }

    /// Set the priority.
    pub fn with_priority(
        mut self,
        priority: u8,
    ) -> Self {
        self.priority = priority;
        self
    }

    /// Set the correlation ID.
    pub fn with_correlation_id(
        mut self,
        correlation_id: impl Into<String>,
    ) -> Self {
        self.correlation_id = Some(correlation_id.into());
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

impl Default for RequestContext {
    fn default() -> Self {
        Self::new()
    }
}

/// Standard request types for utility communication.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Request {
    /// Ping/health check request.
    Ping,
    /// Resolve an entity to its canonical form.
    ResolveEntity {
        /// Entity to resolve.
        entity: Entity,
        /// Optional hints for resolution.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        hints: Option<HashMap<String, serde_json::Value>>,
    },
    /// Query entities matching criteria.
    QueryEntities {
        /// Query parameters.
        query: EntityQuery,
    },
    /// Create or update an entity.
    UpsertEntity {
        /// Entity to create or update.
        entity: Entity,
        /// Whether to merge with existing entity.
        #[serde(default)]
        merge: bool,
    },
    /// Delete an entity.
    DeleteEntity {
        /// Entity ID to delete.
        entity_id: EntityId,
    },
    /// Ingest an observation.
    IngestObservation {
        /// Observation to ingest.
        observation: Observation,
    },
    /// Search observations.
    SearchObservations {
        /// Search parameters.
        query: ObservationQuery,
    },
    /// Create or update a relationship.
    UpsertRelationship {
        /// Relationship to create or update.
        relationship: Relationship,
    },
    /// Delete a relationship.
    DeleteRelationship {
        /// Relationship ID to delete.
        relationship_id: RelationshipId,
    },
    /// Traverse graph from a starting entity.
    TraverseGraph {
        /// Starting entity ID.
        start_entity_id: EntityId,
        /// Traversal parameters.
        params: GraphTraversalParams,
    },
    /// Export data.
    ExportData {
        /// Export parameters.
        params: ExportParams,
    },
    /// Import data.
    ImportData {
        /// Import parameters.
        params: ImportParams,
    },
    /// Enrich an entity.
    EnrichEntity {
        /// Entity ID to enrich.
        entity_id: EntityId,
        /// Enrichment parameters.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        params: Option<EnrichmentParams>,
    },
    /// Correlate observations.
    CorrelateObservations {
        /// Correlation parameters.
        params: CorrelationParams,
    },
    /// Manage evidence.
    ManageEvidence {
        /// Evidence operation.
        operation: EvidenceOperation,
    },
    /// Manage sources.
    ManageSource {
        /// Source operation.
        operation: SourceOperation,
    },
    /// Manage investigation.
    ManageInvestigation {
        /// Investigation operation.
        operation: InvestigationOperation,
    },
    /// Execute analytical query.
    AnalyticalQuery {
        /// Query parameters.
        query: AnalyticalQuery,
    },
    /// Custom request for extensibility.
    Custom {
        /// Custom operation name.
        operation: String,
        /// Custom payload.
        payload: serde_json::Value,
    },
}

/// Entity query parameters.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EntityQuery {
    /// Filter by entity type.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entity_type: Option<EntityType>,
    /// Filter by name pattern.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name_pattern: Option<String>,
    /// Filter by attribute key-value pairs.
    #[serde(default)]
    pub attributes: HashMap<String, serde_json::Value>,
    /// Filter by source IDs.
    #[serde(default)]
    pub source_ids: Vec<SourceId>,
    /// Maximum results to return.
    #[serde(default = "default_limit")]
    pub limit: usize,
    /// Offset for pagination.
    #[serde(default)]
    pub offset: usize,
    /// Sort field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sort_by: Option<String>,
    /// Sort order.
    #[serde(default)]
    pub sort_desc: bool,
}

fn default_limit() -> usize {
    100
}

impl Default for EntityQuery {
    fn default() -> Self {
        Self {
            entity_type: None,
            name_pattern: None,
            attributes: HashMap::new(),
            source_ids: Vec::new(),
            limit: default_limit(),
            offset: 0,
            sort_by: None,
            sort_desc: false,
        }
    }
}

/// Observation query parameters.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ObservationQuery {
    /// Filter by observation type.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub observation_type: Option<ObservationType>,
    /// Filter by subject entity ID.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subject_entity_id: Option<EntityId>,
    /// Filter by source ID.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_id: Option<SourceId>,
    /// Filter by time range.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub time_range: Option<TimestampRange>,
    /// Filter by confidence level.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_confidence: Option<ConfidenceLevel>,
    /// Maximum results to return.
    #[serde(default = "default_limit")]
    pub limit: usize,
    /// Offset for pagination.
    #[serde(default)]
    pub offset: usize,
    /// Sort field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sort_by: Option<String>,
    /// Sort order.
    #[serde(default)]
    pub sort_desc: bool,
}

impl Default for ObservationQuery {
    fn default() -> Self {
        Self {
            observation_type: None,
            subject_entity_id: None,
            source_id: None,
            time_range: None,
            min_confidence: None,
            limit: default_limit(),
            offset: 0,
            sort_by: None,
            sort_desc: false,
        }
    }
}

/// Graph traversal parameters.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GraphTraversalParams {
    /// Maximum depth to traverse.
    #[serde(default = "default_max_depth")]
    pub max_depth: usize,
    /// Relationship types to follow.
    #[serde(default)]
    pub relationship_types: Vec<RelationshipType>,
    /// Direction to traverse.
    #[serde(default)]
    pub direction: TraversalDirection,
    /// Maximum nodes to visit.
    #[serde(default = "default_max_nodes")]
    pub max_nodes: usize,
    /// Whether to include the starting node.
    #[serde(default = "default_true")]
    pub include_start: bool,
    /// Filter for visited entities.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entity_filter: Option<EntityQuery>,
}

fn default_max_depth() -> usize {
    3
}

fn default_max_nodes() -> usize {
    1000
}

fn default_true() -> bool {
    true
}

impl Default for GraphTraversalParams {
    fn default() -> Self {
        Self {
            max_depth: default_max_depth(),
            relationship_types: Vec::new(),
            direction: TraversalDirection::Outgoing,
            max_nodes: default_max_nodes(),
            include_start: default_true(),
            entity_filter: None,
        }
    }
}

/// Traversal direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum TraversalDirection {
    /// Follow outgoing relationships only.
    #[default]
    Outgoing,
    /// Follow incoming relationships only.
    Incoming,
    /// Follow both directions.
    Both,
}

/// Export parameters.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExportParams {
    /// Export format.
    pub format: SerializationFormat,
    /// Entities to export (empty = all).
    #[serde(default)]
    pub entity_ids: Vec<EntityId>,
    /// Include relationships.
    #[serde(default = "default_true")]
    pub include_relationships: bool,
    /// Include observations.
    #[serde(default = "default_true")]
    pub include_observations: bool,
    /// Include evidence.
    #[serde(default)]
    pub include_evidence: bool,
    /// Output path.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output_path: Option<String>,
}

/// Import parameters.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ImportParams {
    /// Import format.
    pub format: SerializationFormat,
    /// Input data or path.
    pub input: ImportSource,
    /// Whether to merge with existing data.
    #[serde(default)]
    pub merge: bool,
    /// Conflict resolution strategy.
    #[serde(default)]
    pub conflict_strategy: ConflictStrategy,
}

/// Import source.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ImportSource {
    /// Raw JSON data.
    Data(serde_json::Value),
    /// File path.
    FilePath(String),
    /// URL.
    Url(String),
}

/// Conflict resolution strategy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ConflictStrategy {
    /// Skip conflicting records.
    #[default]
    Skip,
    /// Overwrite existing records.
    Overwrite,
    /// Merge conflicting records.
    Merge,
    /// Fail on conflict.
    Fail,
}

/// Enrichment parameters.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EnrichmentParams {
    /// Enrichment sources to use.
    #[serde(default)]
    pub sources: Vec<String>,
    /// Maximum enrichments per entity.
    #[serde(default = "default_max_enrichments")]
    pub max_enrichments: usize,
    /// Whether to overwrite existing attributes.
    #[serde(default)]
    pub overwrite: bool,
}

fn default_max_enrichments() -> usize {
    10
}

impl Default for EnrichmentParams {
    fn default() -> Self {
        Self { sources: Vec::new(), max_enrichments: default_max_enrichments(), overwrite: false }
    }
}

/// Correlation parameters.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CorrelationParams {
    /// Observation IDs to correlate (empty = all recent).
    #[serde(default)]
    pub observation_ids: Vec<ObservationId>,
    /// Time window for correlation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub time_window: Option<TimestampRange>,
    /// Minimum similarity threshold.
    #[serde(default = "default_similarity")]
    pub min_similarity: f64,
    /// Entity types to consider.
    #[serde(default)]
    pub entity_types: Vec<EntityType>,
}

fn default_similarity() -> f64 {
    0.7
}

impl Default for CorrelationParams {
    fn default() -> Self {
        Self {
            observation_ids: Vec::new(),
            time_window: None,
            min_similarity: default_similarity(),
            entity_types: Vec::new(),
        }
    }
}

/// Evidence operation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum EvidenceOperation {
    /// Create evidence reference.
    Create(Box<EvidenceReference>),
    /// Get evidence by ID.
    Get { evidence_id: EvidenceId },
    /// Verify evidence integrity.
    Verify { evidence_id: EvidenceId, file_path: String },
    /// List evidence.
    List { limit: usize, offset: usize },
    /// Delete evidence.
    Delete { evidence_id: EvidenceId },
}

/// Source operation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum SourceOperation {
    /// Create source.
    Create(Source),
    /// Get source by ID.
    Get { source_id: SourceId },
    /// Update source.
    Update(Source),
    /// List sources.
    List { limit: usize, offset: usize },
    /// Delete source.
    Delete { source_id: SourceId },
}

/// Investigation operation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum InvestigationOperation {
    /// Create investigation.
    Create { name: String, description: Option<String> },
    /// Get investigation by ID.
    Get { investigation_id: InvestigationId },
    /// Update investigation.
    Update { investigation_id: InvestigationId, name: Option<String>, description: Option<String> },
    /// List investigations.
    List { limit: usize, offset: usize },
    /// Delete investigation.
    Delete { investigation_id: InvestigationId },
    /// Add entity to investigation.
    AddEntity { investigation_id: InvestigationId, entity_id: EntityId },
    /// Remove entity from investigation.
    RemoveEntity { investigation_id: InvestigationId, entity_id: EntityId },
}

/// Analytical query.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AnalyticalQuery {
    /// Query name/identifier.
    pub query_name: String,
    /// Query parameters.
    #[serde(default)]
    pub parameters: HashMap<String, serde_json::Value>,
    /// Time range for analysis.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub time_range: Option<TimestampRange>,
    /// Entities to analyze.
    #[serde(default)]
    pub entity_ids: Vec<EntityId>,
}

/// Get the request type as a string (standalone function to avoid lifetime issues).
fn request_type_ref(req: &Request) -> String {
    match req {
        Request::Ping => "ping".to_string(),
        Request::ResolveEntity { .. } => "resolve_entity".to_string(),
        Request::QueryEntities { .. } => "query_entities".to_string(),
        Request::UpsertEntity { .. } => "upsert_entity".to_string(),
        Request::DeleteEntity { .. } => "delete_entity".to_string(),
        Request::IngestObservation { .. } => "ingest_observation".to_string(),
        Request::SearchObservations { .. } => "search_observations".to_string(),
        Request::UpsertRelationship { .. } => "upsert_relationship".to_string(),
        Request::DeleteRelationship { .. } => "delete_relationship".to_string(),
        Request::TraverseGraph { .. } => "traverse_graph".to_string(),
        Request::ExportData { .. } => "export_data".to_string(),
        Request::ImportData { .. } => "import_data".to_string(),
        Request::EnrichEntity { .. } => "enrich_entity".to_string(),
        Request::CorrelateObservations { .. } => "correlate_observations".to_string(),
        Request::ManageEvidence { .. } => "manage_evidence".to_string(),
        Request::ManageSource { .. } => "manage_source".to_string(),
        Request::ManageInvestigation { .. } => "manage_investigation".to_string(),
        Request::AnalyticalQuery { .. } => "analytical_query".to_string(),
        Request::Custom { operation, .. } => operation.clone(),
    }
}

/// Get the required capability for a request (standalone function).
fn required_capability_ref(req: &Request) -> Option<Capability> {
    match req {
        Request::Ping
        | Request::ExportData { .. }
        | Request::ImportData { .. }
        | Request::ManageInvestigation { .. }
        | Request::AnalyticalQuery { .. } => None,
        Request::ResolveEntity { .. }
        | Request::UpsertEntity { .. }
        | Request::DeleteEntity { .. }
        | Request::EnrichEntity { .. } => Some(Capability::EntityResolution),
        Request::QueryEntities { .. } => Some(Capability::EntityQuery),
        Request::IngestObservation { .. } => Some(Capability::ObservationIngest),
        Request::SearchObservations { .. } | Request::CorrelateObservations { .. } => {
            Some(Capability::ObservationSearch)
        }
        Request::UpsertRelationship { .. } | Request::DeleteRelationship { .. } => {
            Some(Capability::RelationshipManagement)
        }
        Request::TraverseGraph { .. } => Some(Capability::GraphTraversal),
        Request::ManageEvidence { .. } => Some(Capability::EvidenceManagement),
        Request::ManageSource { .. } => Some(Capability::SourceManagement),
        Request::Custom { .. } => Some(Capability::Custom),
    }
}

impl Request {
    /// Get the request type as a string.
    pub fn request_type(&self) -> String {
        request_type_ref(self)
    }

    /// Get the required capability for this request.
    pub fn required_capability(&self) -> Option<Capability> {
        required_capability_ref(self)
    }
}
