//! Example utility implementation demonstrating the mapi interface.
//!
//! This example shows how to implement a Maemstorm utility that conforms
//! to the standard interfaces defined in mapi.

use mapi::{
    Capability, CapabilitySet, Entity, EntityId, EntityType, Error, ErrorCode, InterfaceVersion,
    Observation, ObservationId, ObservationType, Request, RequestContext, RequestId, Response,
    ResponseEnvelope, ResponseMeta, Result, SerializationFormat, SerializationRegistry, Source,
    SourceId, SourceType, Timestamp, Utility, UtilityId, UtilityInfo,
};
use serde_json::Value;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// Example utility that provides entity resolution and observation ingestion.
#[derive(Debug)]
pub struct ExampleUtility {
    id: UtilityId,
    name: String,
    version: String,
    description: String,
    author: String,
    capabilities: CapabilitySet,
    initialized: bool,
    entities: Arc<Mutex<HashMap<EntityId, Entity>>>,
    observations: Arc<Mutex<Vec<Observation>>>,
}

impl ExampleUtility {
    /// Create a new example utility.
    pub fn new() -> Self {
        Self {
            id: UtilityId::new(),
            name: "example-utility".to_string(),
            version: "0.1.0".to_string(),
            description: "An example Maemstorm utility demonstrating the mapi interface".to_string(),
            author: "Maemstorm Contributors".to_string(),
            capabilities: CapabilitySet::from_iter([
                Capability::EntityResolution,
                Capability::ObservationIngest,
                Capability::EntityQuery,
            ]),
            initialized: false,
            entities: Arc::new(Mutex::new(HashMap::new())),
            observations: Arc::new(Mutex::new(Vec::new())),
        }
    }

    /// Handle a request and return a response envelope.
    pub fn handle_request(&mut self, request: Request, context: RequestContext) -> Result<ResponseEnvelope> {
        if !self.initialized {
            return Err(Error::not_initialized("utility not initialized"));
        }

        let start = std::time::Instant::now();
        let response = self.process_request(request)?;
        let processing_time = start.elapsed().as_millis() as u64;

        let meta = ResponseMeta::success(context.request_id)
            .with_processing_time(processing_time)
            .with_capability(response.required_capability().unwrap_or(Capability::Custom))
            .with_responder(self.id);

        Ok(ResponseEnvelope::new(meta, response))
    }

    /// Process a request and return a response.
    fn process_request(&mut self, request: Request) -> Result<Response> {
        match request {
            Request::Ping => Ok(Response::Pong {
                server_time: Timestamp::now(),
            }),

            Request::ResolveEntity { entity, hints: _ } => {
                let mut entities = self.entities.lock().unwrap();
                let resolved = entities
                    .entry(entity.id)
                    .or_insert(entity.clone())
                    .clone();
                Ok(Response::EntityResolved {
                    entity: resolved,
                    created: !entities.contains_key(&entity.id),
                })
            }

            Request::QueryEntities { query } => {
                let entities = self.entities.lock().unwrap();
                let mut results: Vec<Entity> = entities
                    .values()
                    .filter(|e| {
                        if let Some(ref t) = query.entity_type {
                            if e.entity_type != *t {
                                return false;
                            }
                        }
                        if let Some(ref pattern) = query.name_pattern {
                            if !e.name.contains(pattern) {
                                return false;
                            }
                        }
                        true
                    })
                    .cloned()
                    .collect();

                let total = results.len();
                results.sort_by(|a, b| a.name.cmp(&b.name));
                let paginated: Vec<Entity> = results
                    .into_iter()
                    .skip(query.offset)
                    .take(query.limit)
                    .collect();

                Ok(Response::Entities {
                    entities: paginated,
                    total_count: Some(total),
                    has_more: query.offset + query.limit < total,
                })
            }

            Request::UpsertEntity { entity, merge: _ } => {
                let mut entities = self.entities.lock().unwrap();
                let created = !entities.contains_key(&entity.id);
                entities.insert(entity.id, entity.clone());
                Ok(Response::EntityUpserted { entity, created })
            }

            Request::DeleteEntity { entity_id } => {
                let mut entities = self.entities.lock().unwrap();
                entities.remove(&entity_id);
                Ok(Response::EntityDeleted { entity_id })
            }

            Request::IngestObservation { observation } => {
                let mut observations = self.observations.lock().unwrap();
                observations.push(observation.clone());
                Ok(Response::ObservationIngested { observation })
            }

            Request::SearchObservations { query } => {
                let observations = self.observations.lock().unwrap();
                let mut results: Vec<Observation> = observations
                    .iter()
                    .filter(|o| {
                        if let Some(ref t) = query.observation_type {
                            if o.observation_type != *t {
                                return false;
                            }
                        }
                        if let Some(ref id) = query.subject_entity_id {
                            if o.subject_entity_id != *id {
                                return false;
                            }
                        }
                        if let Some(ref id) = query.source_id {
                            if o.source_id != *id {
                                return false;
                            }
                        }
                        true
                    })
                    .cloned()
                    .collect();

                let total = results.len();
                results.sort_by(|a, b| b.collected_at.cmp(&a.collected_at));
                let paginated: Vec<Observation> = results
                    .into_iter()
                    .skip(query.offset)
                    .take(query.limit)
                    .collect();

                Ok(Response::Observations {
                    observations: paginated,
                    total_count: Some(total),
                    has_more: query.offset + query.limit < total,
                })
            }

            _ => Ok(Response::Error {
                code: ErrorCode::UnsupportedOperation,
                message: format!("operation not supported: {}", request.request_type()),
                details: None,
                retryable: false,
            }),
        }
    }

    /// Get entity count.
    pub fn entity_count(&self) -> usize {
        self.entities.lock().unwrap().len()
    }

    /// Get observation count.
    pub fn observation_count(&self) -> usize {
        self.observations.lock().unwrap().len()
    }
}

impl Default for ExampleUtility {
    fn default() -> Self {
        Self::new()
    }
}

impl Utility for ExampleUtility {
    fn id(&self) -> UtilityId {
        self.id
    }

    fn name(&self) -> &str {
        &self.name
    }

    fn version(&self) -> &str {
        &self.version
    }

    fn interface_version(&self) -> InterfaceVersion {
        InterfaceVersion::CURRENT
    }

    fn description(&self) -> &str {
        &self.description
    }

    fn author(&self) -> &str {
        &self.author
    }

    fn capabilities(&self) -> CapabilitySet {
        self.capabilities
    }

    fn initialize(&mut self, _config: Option<&Value>) -> Result<()> {
        self.initialized = true;
        Ok(())
    }

    fn shutdown(&mut self) -> Result<()> {
        self.initialized = false;
        Ok(())
    }

    fn health_check(&self) -> bool {
        self.initialized
    }
}

fn main() -> Result<()> {
    // Create the utility
    let mut utility = ExampleUtility::new();

    // Initialize the utility
    utility.initialize(None)?;

    println!("Utility: {} v{}", utility.name(), utility.version());
    println!("Capabilities: {}", utility.capabilities());
    println!("Health check: {}", utility.health_check());

    // Create a request context
    let context = RequestContext::new()
        .with_capability(Capability::EntityResolution)
        .with_source(utility.id());

    // Create a test entity
    let entity = Entity::builder()
        .entity_type(EntityType::Domain)
        .name("example.org")
        .build()?;

    // Create a resolve entity request
    let request = Request::ResolveEntity {
        entity: entity.clone(),
        hints: None,
    };

    // Handle the request
    let envelope = utility.handle_request(request, context)?;

    println!("\nResponse:");
    println!("  Status: {}", envelope.meta.status);
    println!("  Type: {}", envelope.payload.response_type());
    println!("  Processing time: {}ms", envelope.meta.processing_time_ms);

    if let Response::EntityResolved { entity, created } = &envelope.payload {
        println!("  Resolved entity: {} (created: {})", entity.name, created);
    }

    // Test observation ingestion
    let source = Source::builder()
        .source_type(SourceType::Tool)
        .name("test-scanner")
        .build()?;

    let observation = Observation::builder()
        .observation_type(ObservationType::DnsResolution)
        .subject_entity_id(entity.id)
        .observed_value(serde_json::json!({"ip": "192.0.2.1"}))?
        .source_id(source.id)
        .build()?;

    let context = RequestContext::new()
        .with_capability(Capability::ObservationIngest)
        .with_source(utility.id());

    let request = Request::IngestObservation { observation };
    let envelope = utility.handle_request(request, context)?;

    println!("\nObservation ingested:");
    println!("  Status: {}", envelope.meta.status);
    println!("  Observations stored: {}", utility.observation_count());

    // Test serialization
    let registry = SerializationRegistry::new();
    registry.register(SerializationFormat::Json, Box::new(mapi::JsonSerializer::new()));

    let response = Response::Pong {
        server_time: Timestamp::now(),
    };

    let bytes = registry.serialize(&response, SerializationFormat::Json)?;
    println!("\nSerialized response ({} bytes):", bytes.len());
    println!("{}", String::from_utf8_lossy(&bytes));

    // Shutdown
    utility.shutdown()?;
    println!("\nUtility shutdown complete.");

    Ok(())
}