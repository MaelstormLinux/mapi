//! Integration tests for mapi.

use mapi::{
    Capability, CapabilitySet, Entity, EntityBuilder, EntityId, EntityType, Error, ErrorCode,
    InterfaceVersion, Observation, ObservationBuilder, ObservationId, ObservationType, Request,
    RequestContext, RequestId, Response, ResponseEnvelope, ResponseMeta, SerializationFormat,
    SerializationRegistry, Source, SourceBuilder, SourceId, SourceType, Timestamp, Utility,
    UtilityId, UtilityInfo,
};
use std::collections::HashMap;

#[test]
fn test_utility_interface() {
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

    let utility = TestUtility;
    assert_eq!(utility.name(), "test-utility");
    assert_eq!(utility.version(), "0.1.0");
    assert!(utility.capabilities().contains(Capability::EntityResolution));
    assert!(utility.health_check());

    let info = utility.info();
    assert_eq!(info.name, "test-utility");
    assert_eq!(info.capabilities.len(), 2);
}

#[test]
fn test_request_response_cycle() {
    let entity = EntityBuilder::default()
        .entity_type(EntityType::Domain)
        .name("test.com")
        .build()
        .unwrap();

    let context = RequestContext::new()
        .with_capability(Capability::EntityResolution)
        .with_source(UtilityId::new());

    let request = Request::ResolveEntity {
        entity: entity.clone(),
        hints: None,
    };

    assert_eq!(request.request_type(), "resolve_entity");
    assert_eq!(request.required_capability(), Some(Capability::EntityResolution));

    let response = Response::EntityResolved {
        entity: entity.clone(),
        created: true,
    };

    assert_eq!(response.response_type(), "entity_resolved");
    assert!(response.is_success());

    let envelope = ResponseEnvelope::success(context.request_id, response);
    assert!(envelope.is_success());
    assert_eq!(envelope.meta.status, mapi::OperationStatus::Success);
}

#[test]
fn test_serialization_roundtrip() {
    let registry = SerializationRegistry::new();
    registry.register(SerializationFormat::Json, Box::new(mapi::JsonSerializer::new()));

    let entity = EntityBuilder::default()
        .entity_type(EntityType::Domain)
        .name("example.org")
        .build()
        .unwrap();

    // Test direct serialization
    let bytes = registry.serialize(&entity, SerializationFormat::Json).unwrap();
    let deserialized: Entity = registry.deserialize(&bytes, SerializationFormat::Json).unwrap();
    assert_eq!(entity, deserialized);

    // Test envelope serialization
    let envelope = mapi::SerializationEnvelope::new(entity.clone(), SerializationFormat::Json);
    let bytes = registry.serialize(&envelope, SerializationFormat::Json).unwrap();
    let deserialized: mapi::SerializationEnvelope<Entity> =
        registry.deserialize(&bytes, SerializationFormat::Json).unwrap();
    assert_eq!(envelope.data, deserialized.data);
}

#[test]
fn test_version_compatibility() {
    let v1 = InterfaceVersion::parse("1.0.0").unwrap();
    let v2 = InterfaceVersion::parse("1.2.3").unwrap();
    let v3 = InterfaceVersion::parse("2.0.0").unwrap();

    assert!(v1.is_compatible_with(&v2));
    assert!(v2.is_compatible_with(&v1));
    assert!(!v1.is_compatible_with(&v3));
    assert!(!v3.is_compatible_with(&v1));

    let compat = mapi::VersionCompatibility::check(v1, v2);
    assert!(compat.is_compatible());
    assert!(!compat.migration_required);

    let compat = mapi::VersionCompatibility::check(v1, v3);
    assert!(!compat.is_compatible());
    assert!(compat.migration_required);
    assert!(!compat.breaking_changes.is_empty());
}

#[test]
fn test_error_handling() {
    let err = Error::not_found("Entity", "ent_123");
    assert_eq!(err.code(), ErrorCode::NotFound);
    assert!(!err.is_retryable());

    let err = Error::timeout("request timed out", 5000);
    assert_eq!(err.code(), ErrorCode::Timeout);
    assert!(err.is_retryable());

    let (code, message, details, retryable) = err.to_response_parts();
    assert_eq!(code, ErrorCode::Timeout);
    assert!(message.contains("timeout"));
    assert!(details.is_some());
    assert!(retryable);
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

    assert!(set1.is_subset(&set1.union(&set2)));
    assert!(set1.overlaps(&set2));
    assert!(!set1.overlaps(&CapabilitySet::from_iter([Capability::DataExport])));
}

#[test]
fn test_request_context() {
    let context = RequestContext::new()
        .with_source(UtilityId::new())
        .with_target(UtilityId::new())
        .with_capability(Capability::EntityResolution)
        .with_timeout(60000)
        .with_priority(10)
        .with_correlation_id("corr-123")
        .with_metadata("key", serde_json::json!("value"));

    assert!(context.source_utility_id.is_some());
    assert!(context.target_utility_id.is_some());
    assert_eq!(context.required_capability, Some(Capability::EntityResolution));
    assert_eq!(context.timeout_ms, 60000);
    assert_eq!(context.priority, 10);
    assert_eq!(context.correlation_id, Some("corr-123".to_string()));
    assert!(context.metadata.contains_key("key"));
}

#[test]
fn test_observation_creation() {
    let entity_id = EntityId::new();
    let source_id = SourceId::new();

    let observation = ObservationBuilder::default()
        .observation_type(ObservationType::DnsResolution)
        .subject_entity_id(entity_id)
        .observed_value(serde_json::json!({"ip": "192.0.2.1"}))
        .unwrap()
        .source_id(source_id)
        .description(Some("Test observation".to_string()))
        .build()
        .unwrap();

    assert_eq!(observation.observation_type(), ObservationType::DnsResolution);
    assert_eq!(observation.subject_entity_id(), &entity_id);
    assert_eq!(observation.source_id(), &source_id);
    assert_eq!(observation.description(), Some("Test observation"));
}

#[test]
fn test_source_creation() {
    let source = SourceBuilder::default()
        .source_type(SourceType::Web)
        .name("Test Source")
        .url_str("https://example.org")
        .unwrap()
        .description(Some("A test source".to_string()))
        .build()
        .unwrap();

    assert_eq!(source.source_type(), SourceType::Web);
    assert_eq!(source.name(), "Test Source");
    assert_eq!(source.url().unwrap().as_str(), "https://example.org/");
}

#[test]
fn test_serialization_format() {
    for format in SerializationFormat::all() {
        assert!(!format.name().is_empty());
        assert!(!format.extension().is_empty());
        assert!(!format.mime_type().is_empty());

        let parsed = SerializationFormat::from_str(format.name()).unwrap();
        assert_eq!(parsed, format);
    }
}

#[test]
fn test_utility_id_generation() {
    let id1 = UtilityId::new();
    let id2 = UtilityId::new();
    assert_ne!(id1, id2);

    let id3 = UtilityId::from_uuid(id1.as_uuid());
    assert_eq!(id1, id3);
}

#[test]
fn test_interface_version_serialization() {
    let version = InterfaceVersion::parse("1.2.3").unwrap();
    let json = serde_json::to_string(&version).unwrap();
    let deserialized: InterfaceVersion = serde_json::from_str(&json).unwrap();
    assert_eq!(version, deserialized);
}

#[test]
fn test_response_meta() {
    let req_id = RequestId::new();
    let meta = ResponseMeta::success(req_id)
        .with_processing_time(100)
        .with_capability(Capability::EntityResolution)
        .with_responder(UtilityId::new());

    assert_eq!(meta.status, mapi::OperationStatus::Success);
    assert_eq!(meta.processing_time_ms, 100);
    assert_eq!(meta.handled_by_capability, Some(Capability::EntityResolution));
    assert!(meta.responder_utility_id.is_some());
    assert!(meta.is_success());

    let meta = ResponseMeta::failure(req_id);
    assert_eq!(meta.status, mapi::OperationStatus::Failure);
    assert!(!meta.is_success());
}

#[test]
fn test_custom_request_response() {
    let request = Request::Custom {
        operation: "custom_op".to_string(),
        payload: serde_json::json!({"data": "test"}),
    };
    assert_eq!(request.request_type(), "custom_op");
    assert_eq!(request.required_capability(), Some(Capability::Custom));

    let response = Response::Custom {
        operation: "custom_op".to_string(),
        payload: serde_json::json!({"result": "ok"}),
    };
    assert_eq!(response.response_type(), "custom_op");
    assert!(response.is_success());
}

#[test]
fn test_validation_detail_serialization() {
    let detail = mapi::ValidationDetail {
        field: "name".to_string(),
        rule: "length".to_string(),
        expected: Some("min 3".to_string()),
        actual: Some("ab".to_string()),
        message: "too short".to_string(),
    };

    let json = serde_json::to_string(&detail).unwrap();
    let deserialized: mapi::ValidationDetail = serde_json::from_str(&json).unwrap();
    assert_eq!(detail, deserialized);
}

#[test]
fn test_mcore_error_conversion() {
    let mcore_err = mapi::McoreError::invalid_entity("test");
    let err: Error = mcore_err.into();
    assert_eq!(err.code(), ErrorCode::ValidationFailed);
}

#[test]
fn test_registry_multiple_formats() {
    let mut registry = SerializationRegistry::new();
    registry.register(SerializationFormat::Json, Box::new(mapi::JsonSerializer::new()));

    let value = serde_json::json!({"test": "value"});

    // JSON should work
    let bytes = registry.serialize(&value, SerializationFormat::Json).unwrap();
    let deserialized: serde_json::Value = registry.deserialize(&bytes, SerializationFormat::Json).unwrap();
    assert_eq!(value, deserialized);

    // MessagePack should fail (not registered)
    let result = registry.serialize(&value, SerializationFormat::MessagePack);
    assert!(result.is_err());
}

#[test]
fn test_envelope_compatibility_check() {
    let old_version = InterfaceVersion::parse("0.1.0").unwrap();
    let current_version = InterfaceVersion::CURRENT;

    let mut envelope = mapi::SerializationEnvelope::new(
        serde_json::json!({"test": "value"}),
        SerializationFormat::Json,
    );
    envelope.interface_version = old_version;

    // Should be compatible (same major version)
    assert!(envelope.is_compatible());

    // Test with incompatible version
    envelope.interface_version = InterfaceVersion::parse("1.0.0").unwrap();
    assert!(envelope.is_compatible());

    envelope.interface_version = InterfaceVersion::parse("2.0.0").unwrap();
    assert!(!envelope.is_compatible());
}

#[test]
fn test_request_types() {
    let entity = EntityBuilder::default()
        .entity_type(EntityType::Domain)
        .name("test.com")
        .build()
        .unwrap();

    let requests = vec![
        Request::Ping,
        Request::ResolveEntity { entity: entity.clone(), hints: None },
        Request::QueryEntities { query: Default::default() },
        Request::UpsertEntity { entity: entity.clone(), merge: false },
        Request::DeleteEntity { entity_id: entity.id },
    ];

    for req in requests {
        let _type_str = req.request_type();
        let _cap = req.required_capability();
    }
}

#[test]
fn test_response_types() {
    let entity = EntityBuilder::default()
        .entity_type(EntityType::Domain)
        .name("test.com")
        .build()
        .unwrap();

    let responses = vec![
        Response::Pong { server_time: Timestamp::now() },
        Response::EntityResolved { entity: entity.clone(), created: true },
        Response::Entities { entities: vec![entity.clone()], total_count: Some(1), has_more: false },
        Response::EntityUpserted { entity: entity.clone(), created: true },
        Response::EntityDeleted { entity_id: entity.id },
    ];

    for resp in responses {
        let _type_str = resp.response_type();
        let _success = resp.is_success();
    }
}