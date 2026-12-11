//! Basic usage example for mapi interfaces.
//!
//! This example demonstrates the core interface types and their usage.

use mapi::{
    Capability, CapabilitySet, Entity, EntityBuilder, EntityId, EntityType, InterfaceVersion,
    Observation, ObservationBuilder, ObservationId, ObservationType, Request, RequestContext,
    RequestId, Response, ResponseEnvelope, ResponseMeta, SerializationFormat, Source,
    SourceBuilder, SourceId, SourceType, Timestamp, Utility, UtilityId, UtilityInfo,
};
use std::collections::HashMap;

fn main() -> mapi::Result<()> {
    println!("=== mapi Basic Usage Example ===\n");

    // 1. Create and use identifiers
    println!("1. Identifiers:");
    let entity_id = EntityId::new();
    let observation_id = ObservationId::new();
    let source_id = SourceId::new();
    let request_id = RequestId::new();
    let utility_id = UtilityId::new();

    println!("   EntityId: {}", entity_id);
    println!("   ObservationId: {}", observation_id);
    println!("   SourceId: {}", source_id);
    println!("   RequestId: {}", request_id);
    println!("   UtilityId: {}", utility_id);

    // 2. Create entities
    println!("\n2. Entities:");
    let entity = EntityBuilder::default()
        .entity_type(EntityType::Domain)
        .name("example.org")
        .description(Some("Example domain".to_string()))
        .source(source_id)
        .build()?;
    println!("   Created entity: {} ({})", entity.name, entity.id);

    // 3. Create observations
    println!("\n3. Observations:");
    let observation = ObservationBuilder::default()
        .observation_type(ObservationType::DnsResolution)
        .subject_entity_id(entity.id)
        .observed_value(serde_json::json!({"ip": "192.0.2.1"}))?
        .source_id(source_id)
        .description(Some("DNS resolution for example.org".to_string()))
        .build()?;
    println!("   Created observation: {} on {}", observation.observation_type, observation.subject_entity_id);

    // 4. Create sources
    println!("\n4. Sources:");
    let source = SourceBuilder::default()
        .source_type(SourceType::Web)
        .name("Example Scanner")
        .url_str("https://scanner.example.org")?
        .description(Some("A test scanner".to_string()))
        .build()?;
    println!("   Created source: {} ({})", source.name, source.id);

    // 5. Capabilities
    println!("\n5. Capabilities:");
    let caps = CapabilitySet::from_iter([
        Capability::EntityResolution,
        Capability::ObservationIngest,
        Capability::EntityQuery,
    ]);
    println!("   Capabilities: {}", caps);
    println!("   Has EntityResolution: {}", caps.contains(Capability::EntityResolution));

    // 6. Request/Response
    println!("\n6. Request/Response:");
    let context = RequestContext::new()
        .with_capability(Capability::EntityResolution)
        .with_source(utility_id);

    let request = Request::ResolveEntity {
        entity: entity.clone(),
        hints: None,
    };
    println!("   Request type: {}", request.request_type());
    println!("   Required capability: {:?}", request.required_capability());

    let response = Response::EntityResolved {
        entity: entity.clone(),
        created: true,
    };
    println!("   Response type: {}", response.response_type());
    println!("   Is success: {}", response.is_success());

    // 7. Response envelope
    println!("\n7. Response Envelope:");
    let envelope = ResponseEnvelope::success(request_id, response);
    println!("   Envelope success: {}", envelope.is_success());
    println!("   Meta status: {}", envelope.meta.status);

    // 8. Versioning
    println!("\n8. Versioning:");
    let version = InterfaceVersion::CURRENT;
    println!("   Current interface version: {}", version);
    println!("   Compatible with 0.1.0: {}", version.is_compatible_with(&InterfaceVersion::parse("0.1.0")?));

    // 9. Serialization
    println!("\n9. Serialization:");
    let json = serde_json::to_string_pretty(&entity)?;
    println!("   Entity JSON ({} bytes):", json.len());
    println!("{}", json);

    // 10. Utility info
    println!("\n10. Utility Info:");
    struct TestUtility;
    impl Utility for TestUtility {
        fn name(&self) -> &str { "test-utility" }
        fn version(&self) -> &str { "1.0.0" }
        fn description(&self) -> &str { "A test utility" }
        fn author(&self) -> &str { "Test Author" }
        fn capabilities(&self) -> CapabilitySet {
            CapabilitySet::from_iter([Capability::EntityResolution])
        }
    }
    let test_util = TestUtility;
    let info = test_util.info();
    println!("   Utility info: {} v{} by {}", info.name, info.version, info.author);
    println!("   Capabilities: {}", info.capabilities);

    println!("\n=== Example completed successfully ===");
    Ok(())
}