# mapi — Maemstorm Common Interface Layer

[![Crates.io](https://img.shields.io/crates/v/mapi.svg)](https://crates.io/crates/mapi)
[![Documentation](https://docs.rs/mapi/badge.svg)](https://docs.rs/mapi)
[![License](https://img.shields.io/badge/license-GPL--3.0--or--later-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-2024-orange.svg)](https://blog.rust-lang.org/2024/10/17/Rust-2024.html)

**mapi** is the shared interface layer for the Maemstorm intelligence ecosystem. It defines consistent communication contracts and interfaces that enable independently developed Maemstorm utilities to exchange data and interact through predictable, versioned interfaces.

## Overview

Maemstorm is an open-source intelligence and Linux distribution project composed of multiple specialized utilities. `mapi` serves as the common language these utilities speak, ensuring:

- **Standardized interfaces** across all utilities
- **Consistent request/response structures** for inter-utility communication
- **Versioned contracts** with explicit compatibility guarantees
- **Shared data models** (reusing `mcore` types) for seamless data exchange
- **Capability discovery** for dynamic utility composition

## Architecture

```text
mapi/
+-- interfaces/          # Core interface definitions
|   +-- utility.rs       # Utility identification & registration
|   +-- request.rs       # Request types & context
|   +-- response.rs      # Response types & metadata
|   +-- capability.rs    # Capability discovery
+-- contracts/           # Shared data contracts (re-exports mcore)
+-- errors/              # Standardized error representations
+-- versioning/          # Interface version management
+-- serialization/       # Serialization formats & schema validation
```

## Key Components

### 1. Utility Interface (`Utility` trait)

All Maemstorm utilities implement the `Utility` trait:

```rust
use mapi::{Utility, Capability, CapabilitySet, UtilityInfo, UtilityId};

struct MyUtility;

impl Utility for MyUtility {
    fn name(&self) -> &str { "my-utility" }
    fn version(&self) -> &str { "0.1.0" }
    fn description(&self) -> &str { "My utility description" }
    fn author(&self) -> &str { "My Name" }
    fn capabilities(&self) -> CapabilitySet {
        CapabilitySet::from_iter([
            Capability::EntityResolution,
            Capability::ObservationIngest,
        ])
    }
    fn initialize(&mut self, config: Option<&serde_json::Value>) -> mapi::Result<()> {
        // Setup logic
        Ok(())
    }
}
```

### 2. Request/Response Communication

Utilities communicate using standardized requests and responses:

```rust
use mapi::{Request, Response, RequestContext, RequestId, ResponseEnvelope, UtilityId, Capability};

fn main() -> mapi::Result<()> {
    let utility_id = UtilityId::new();
    let entity = mapi::Entity::builder()
        .entity_type(mapi::EntityType::Domain)
        .name("example.org")
        .build()?;

    let context = RequestContext::new()
        .with_capability(Capability::EntityResolution)
        .with_source(utility_id);

    let request = Request::ResolveEntity {
        entity: entity.clone(),
        hints: None,
    };

    // In a real utility, you'd call utility.handle_request(request, context)?;
    let _envelope = ResponseEnvelope::success(RequestId::new(), Response::EntityResolved {
        entity,
        created: true,
    });
    
    Ok(())
}
```

### 3. Data Contracts (from `mcore`)

All data types are re-exported from `mcore` for consistency:

- **Entities**: `Entity`, `EntityType`, `EntityBuilder`
- **Observations**: `Observation`, `ObservationType`, `ObservationBuilder`
- **Relationships**: `Relationship`, `RelationshipType`, `RelationshipBuilder`
- **Evidence**: `EvidenceReference`, `EvidenceType`, `EvidenceBuilder`
- **Sources**: `Source`, `SourceType`, `SourceBuilder`
- **Identifiers**: `EntityId`, `ObservationId`, `SourceId`, etc.
- **Provenance**: `Confidence`, `Collection`, `ConfidenceLevel`

### 4. Capability Discovery

Utilities declare capabilities for dynamic discovery:

```rust
use mapi::{Capability, CapabilitySet};

fn main() {
    let caps = CapabilitySet::from_iter([
        Capability::EntityResolution,
        Capability::ObservationIngest,
        Capability::GraphTraversal,
    ]);

    // Check capabilities
    if caps.contains(Capability::EntityResolution) {
        // Utility can resolve entities
    }

    // Set operations
    let other_caps = CapabilitySet::from_iter([
        Capability::EntityQuery,
        Capability::ObservationSearch,
    ]);
    let combined = caps.union(&other_caps);
    let common = caps.intersection(&other_caps);
}
```

### 5. Versioning

Interface versions use semantic versioning with compatibility checks:

```rust
use mapi::{InterfaceVersion, VersionCompatibility};

fn main() -> mapi::Result<()> {
    let v1 = InterfaceVersion::parse("1.0.0")?;
    let v2 = InterfaceVersion::parse("1.2.3")?;

    // Check compatibility (same major version = compatible)
    assert!(v1.is_compatible_with(&v2));

    // Detailed compatibility info
    let compat = VersionCompatibility::check(v1, v2);
    println!("Compatible: {}", compat.is_compatible());
    Ok(())
}
```

### 6. Error Handling

Standardized errors with machine-readable codes:

```rust
use mapi::{Error, ErrorCode, Result};

fn my_function(input: &str) -> Result<()> {
    if input.is_empty() {
        return Err(Error::validation_failed("input cannot be empty"));
    }
    Ok(())
}

fn main() {
    let err = my_function("").unwrap_err();
    
    // Errors have codes for programmatic handling
    match err.code() {
        ErrorCode::NotFound => { /* handle not found */ }
        ErrorCode::ValidationFailed => { /* handle validation */ }
        _ => { /* handle generically */ }
    }
}
```

### 7. Serialization

Multiple formats with schema validation:

```rust
use mapi::{SerializationFormat, JsonSerializer, serialize, deserialize};

let serializer = JsonSerializer::new();
let entity = mapi::Entity::builder()
    .entity_type(mapi::EntityType::Domain)
    .name("example.org")
    .build()
    .unwrap();

// Serialize
let bytes = serializer.serialize(&entity).unwrap();

// Deserialize
let entity: mapi::Entity = serializer.deserialize(&bytes).unwrap();
```

## Quick Start

Add to your `Cargo.toml`:

```toml
[dependencies]
mapi = { path = "../mapi" }  # or from crates.io when published
```

Basic usage:

```rust
use mapi::{Entity, EntityBuilder, EntityType, EntityId, Source, SourceBuilder, SourceType, SourceId};

fn main() -> mapi::Result<()> {
    // Create an entity
    let entity = EntityBuilder::default()
        .entity_type(EntityType::Domain)
        .name("example.org")
        .build()?;

    // Create a source
    let source = SourceBuilder::default()
        .source_type(SourceType::Web)
        .name("My Scanner")
        .url_str("https://scanner.example.org")?
        .build()?;

    println!("Created entity: {} ({})", entity.name, entity.id);
    println!("Created source: {} ({})", source.name, source.id);

    Ok(())
}
```

## Running Examples

```bash
# Basic usage example
cargo run --example basic_usage

# Full utility implementation example
cargo run --example example_utility
```

## Testing

```bash
# Run all tests
cargo test

# Run integration tests only
cargo test --test integration_tests
```

## Integration with Maemstorm Utilities

`mapi` is designed to be used by all Maemstorm utilities:

| Utility | Purpose | Capabilities |
|---------|---------|--------------|
| `mint` | Asset discovery | EntityResolution, ObservationIngest |
| `dart` | DNS analysis | EntityResolution, GraphTraversal |
| `echo` | Network scanning | ObservationIngest, EntityQuery |
| `osir` | OSINT collection | DataImport, EntityEnrichment |
| `sift` | Data filtering | EntityQuery, ObservationSearch |
| `tide` | Threat intelligence | AnalyticalQuery, Correlation |
| `vera` | Verification | EvidenceManagement, Integrity |
| `radar` | Monitoring | ObservationIngest, Alerting |
| `pivot` | Graph analysis | GraphTraversal, RelationshipManagement |

Each utility implements the `Utility` trait and communicates via `Request`/`Response` types.

## Version Compatibility

| mapi Version | mcore Version | Status |
|-------------|---------------|--------|
| 0.1.x | 0.1.x | Current |

Interface compatibility follows semantic versioning:
- **Patch** (0.1.0 → 0.1.1): Backward compatible, no migration needed
- **Minor** (0.1.0 → 0.2.0): Backward compatible, new features
- **Major** (0.1.0 → 1.0.0): Breaking changes, migration required

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines.

## License

Licensed under GPL-3.0-or-later. See [LICENSE](LICENSE) for details.

## Related Projects

- [mcore](https://github.com/MaelstormLinux/mcore) - Foundational shared library
- [Maemstorm](https://github.com/MaelstormLinux) - Main project repository