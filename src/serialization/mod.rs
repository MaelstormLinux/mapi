//! Serialization support for Maemstorm interfaces.
//!
//! This module provides serialization format definitions and functions
//! for data exchange between utilities.

use crate::contracts::{Identifier, SchemaVersion, Timestamp, Versioned};
use crate::errors::{Error, Result};
use crate::versioning::InterfaceVersion;
use serde::{Deserialize, Serialize};

/// Supported serialization formats.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SerializationFormat {
    /// JSON format.
    Json,
    /// JSON Lines format (one JSON object per line).
    JsonLines,
    /// MessagePack format.
    MessagePack,
    /// CBOR format.
    Cbor,
    /// YAML format.
    Yaml,
    /// TOML format.
    Toml,
}

impl SerializationFormat {
    /// Get the format name.
    pub fn name(&self) -> &'static str {
        match self {
            SerializationFormat::Json => "json",
            SerializationFormat::JsonLines => "jsonl",
            SerializationFormat::MessagePack => "msgpack",
            SerializationFormat::Cbor => "cbor",
            SerializationFormat::Yaml => "yaml",
            SerializationFormat::Toml => "toml",
        }
    }

    /// Get the file extension for this format.
    pub fn extension(&self) -> &'static str {
        match self {
            SerializationFormat::Json => "json",
            SerializationFormat::JsonLines => "jsonl",
            SerializationFormat::MessagePack => "msgpack",
            SerializationFormat::Cbor => "cbor",
            SerializationFormat::Yaml => "yaml",
            SerializationFormat::Toml => "toml",
        }
    }

    /// Get the MIME type for this format.
    pub fn mime_type(&self) -> &'static str {
        match self {
            SerializationFormat::Json => "application/json",
            SerializationFormat::JsonLines => "application/jsonl",
            SerializationFormat::MessagePack => "application/msgpack",
            SerializationFormat::Cbor => "application/cbor",
            SerializationFormat::Yaml => "application/yaml",
            SerializationFormat::Toml => "application/toml",
        }
    }

    /// Check if this format is text-based.
    pub fn is_text(&self) -> bool {
        matches!(
            self,
            SerializationFormat::Json
                | SerializationFormat::JsonLines
                | SerializationFormat::Yaml
                | SerializationFormat::Toml
        )
    }

    /// Check if this format is binary.
    pub fn is_binary(&self) -> bool {
        !self.is_text()
    }

    /// Get all supported formats.
    pub fn all() -> Vec<SerializationFormat> {
        vec![
            SerializationFormat::Json,
            SerializationFormat::JsonLines,
            SerializationFormat::MessagePack,
            SerializationFormat::Cbor,
            SerializationFormat::Yaml,
            SerializationFormat::Toml,
        ]
    }
}

impl std::fmt::Display for SerializationFormat {
    fn fmt(
        &self,
        f: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        write!(f, "{}", self.name())
    }
}

impl std::str::FromStr for SerializationFormat {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self> {
        match s.to_lowercase().as_str() {
            "json" => Ok(SerializationFormat::Json),
            "jsonl" | "json_lines" => Ok(SerializationFormat::JsonLines),
            "msgpack" | "messagepack" => Ok(SerializationFormat::MessagePack),
            "cbor" => Ok(SerializationFormat::Cbor),
            "yaml" | "yml" => Ok(SerializationFormat::Yaml),
            "toml" => Ok(SerializationFormat::Toml),
            _ => Err(Error::serialization_error(format!("unknown serialization format: {}", s))),
        }
    }
}

/// Serialization configuration.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[allow(clippy::struct_excessive_bools)]
pub struct SerializationConfig {
    /// Default format.
    #[serde(default = "default_format")]
    pub default_format: SerializationFormat,
    /// Pretty print output (for text formats).
    #[serde(default = "default_true")]
    pub pretty_print: bool,
    /// Include schema version in output.
    #[serde(default = "default_true")]
    pub include_schema_version: bool,
    /// Include interface version in output.
    #[serde(default = "default_true")]
    pub include_interface_version: bool,
    /// Custom field naming strategy.
    #[serde(default)]
    pub field_naming: FieldNamingStrategy,
    /// Whether to skip null/empty fields.
    #[serde(default)]
    pub skip_null_fields: bool,
}

fn default_format() -> SerializationFormat {
    SerializationFormat::Json
}

fn default_true() -> bool {
    true
}

impl Default for SerializationConfig {
    fn default() -> Self {
        Self {
            default_format: default_format(),
            pretty_print: default_true(),
            include_schema_version: default_true(),
            include_interface_version: default_true(),
            field_naming: FieldNamingStrategy::default(),
            skip_null_fields: false,
        }
    }
}

/// Field naming strategy for serialization.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum FieldNamingStrategy {
    /// Use snake_case (default).
    #[default]
    SnakeCase,
    /// Use camelCase.
    CamelCase,
    /// Use PascalCase.
    PascalCase,
    /// Use kebab-case.
    KebabCase,
    /// Preserve original field names.
    Preserve,
}

/// JSON serializer.
pub struct JsonSerializer {
    config: SerializationConfig,
}

impl JsonSerializer {
    /// Create a new JSON serializer with default config.
    pub fn new() -> Self {
        Self { config: SerializationConfig::default() }
    }

    /// Create a new JSON serializer with custom config.
    pub fn with_config(config: SerializationConfig) -> Self {
        Self { config }
    }

    /// Serialize a value to JSON bytes.
    pub fn serialize<T: Serialize>(
        &self,
        value: &T,
    ) -> Result<Vec<u8>> {
        if self.config.pretty_print {
            serde_json::to_vec_pretty(value).map_err(|e| Error::serialization_error(e.to_string()))
        } else {
            serde_json::to_vec(value).map_err(|e| Error::serialization_error(e.to_string()))
        }
    }

    /// Deserialize JSON bytes to a value.
    pub fn deserialize<T: for<'de> Deserialize<'de>>(
        &self,
        bytes: &[u8],
    ) -> Result<T> {
        serde_json::from_slice(bytes).map_err(|e| Error::serialization_error(e.to_string()))
    }

    /// Get the serialization format.
    pub fn format(&self) -> SerializationFormat {
        SerializationFormat::Json
    }
}

impl Default for JsonSerializer {
    fn default() -> Self {
        Self::new()
    }
}

/// Serialize a value to bytes using the specified format.
pub fn serialize<T: Serialize>(
    value: &T,
    format: SerializationFormat,
    config: &SerializationConfig,
) -> Result<Vec<u8>> {
    match format {
        SerializationFormat::Json => {
            if config.pretty_print {
                serde_json::to_vec_pretty(value)
                    .map_err(|e| Error::serialization_error(e.to_string()))
            } else {
                serde_json::to_vec(value).map_err(|e| Error::serialization_error(e.to_string()))
            }
        }
        SerializationFormat::JsonLines => {
            // For JSON Lines, serialize as JSON and add newline
            let mut bytes =
                serde_json::to_vec(value).map_err(|e| Error::serialization_error(e.to_string()))?;
            bytes.push(b'\n');
            Ok(bytes)
        }
        SerializationFormat::MessagePack => {
            #[cfg(feature = "msgpack")]
            {
                rmp_serde::to_vec(value).map_err(|e| Error::serialization_error(e.to_string()))
            }
            #[cfg(not(feature = "msgpack"))]
            {
                Err(Error::serialization_error(
                    "MessagePack support not enabled. Enable 'msgpack' feature.",
                ))
            }
        }
        SerializationFormat::Cbor => {
            #[cfg(feature = "cbor")]
            {
                let mut buf = Vec::new();
                ciborium::ser::into_writer(value, &mut buf)
                    .map_err(|e| Error::serialization_error(e.to_string()))?;
                Ok(buf)
            }
            #[cfg(not(feature = "cbor"))]
            {
                Err(Error::serialization_error("CBOR support not enabled. Enable 'cbor' feature."))
            }
        }
        SerializationFormat::Yaml => {
            #[cfg(feature = "yaml")]
            {
                serde_yaml::to_string(value)
                    .map_err(|e| Error::serialization_error(e.to_string()))
                    .map(|s| s.into_bytes())
            }
            #[cfg(not(feature = "yaml"))]
            {
                Err(Error::serialization_error("YAML support not enabled. Enable 'yaml' feature."))
            }
        }
        SerializationFormat::Toml => {
            #[cfg(feature = "toml_fmt")]
            {
                toml::to_string(value)
                    .map_err(|e| Error::serialization_error(e.to_string()))
                    .map(|s| s.into_bytes())
            }
            #[cfg(not(feature = "toml_fmt"))]
            {
                Err(Error::serialization_error(
                    "TOML support not enabled. Enable 'toml_fmt' feature.",
                ))
            }
        }
    }
}

/// Deserialize bytes to a value using the specified format.
pub fn deserialize<T: for<'de> Deserialize<'de>>(
    bytes: &[u8],
    format: SerializationFormat,
) -> Result<T> {
    match format {
        SerializationFormat::Json | SerializationFormat::JsonLines => {
            serde_json::from_slice(bytes).map_err(|e| Error::serialization_error(e.to_string()))
        }
        SerializationFormat::MessagePack => {
            #[cfg(feature = "msgpack")]
            {
                rmp_serde::from_slice(bytes).map_err(|e| Error::serialization_error(e.to_string()))
            }
            #[cfg(not(feature = "msgpack"))]
            {
                Err(Error::serialization_error(
                    "MessagePack support not enabled. Enable 'msgpack' feature.",
                ))
            }
        }
        SerializationFormat::Cbor => {
            #[cfg(feature = "cbor")]
            {
                let cursor = std::io::Cursor::new(bytes);
                ciborium::de::from_reader(cursor)
                    .map_err(|e| Error::serialization_error(e.to_string()))
            }
            #[cfg(not(feature = "cbor"))]
            {
                Err(Error::serialization_error("CBOR support not enabled. Enable 'cbor' feature."))
            }
        }
        SerializationFormat::Yaml => {
            #[cfg(feature = "yaml")]
            {
                serde_yaml::from_slice(bytes).map_err(|e| Error::serialization_error(e.to_string()))
            }
            #[cfg(not(feature = "yaml"))]
            {
                Err(Error::serialization_error("YAML support not enabled. Enable 'yaml' feature."))
            }
        }
        SerializationFormat::Toml => {
            #[cfg(feature = "toml_fmt")]
            {
                let s = std::str::from_utf8(bytes)
                    .map_err(|e| Error::serialization_error(e.to_string()))?;
                toml::from_str(s).map_err(|e| Error::serialization_error(e.to_string()))
            }
            #[cfg(not(feature = "toml_fmt"))]
            {
                Err(Error::serialization_error(
                    "TOML support not enabled. Enable 'toml_fmt' feature.",
                ))
            }
        }
    }
}

/// Validate a value against a JSON schema.
pub fn validate_schema(
    value: &serde_json::Value,
    schema: &serde_json::Value,
) -> Result<()> {
    let validator = jsonschema::Validator::new(schema)
        .map_err(|e| Error::schema_validation_error(format!("invalid schema: {}", e)))?;

    let result = validator.validate(value);
    if let Err(errors) = result {
        let messages: Vec<String> = errors.map(|e| e.to_string()).collect();
        return Err(Error::schema_validation_error(messages.join("; ")));
    }
    Ok(())
}

/// Serialization envelope for versioned data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SerializationEnvelope<T> {
    /// Schema version of the data.
    pub schema_version: SchemaVersion,
    /// Interface version.
    pub interface_version: InterfaceVersion,
    /// Serialization format used.
    pub format: SerializationFormat,
    /// Timestamp of serialization.
    pub timestamp: Timestamp,
    /// The actual data.
    pub data: T,
}

impl<T> SerializationEnvelope<T> {
    /// Create a new envelope.
    pub fn new(
        data: T,
        format: SerializationFormat,
    ) -> Self {
        Self {
            schema_version: SchemaVersion::CURRENT,
            interface_version: InterfaceVersion::CURRENT,
            format,
            timestamp: Timestamp::now(),
            data,
        }
    }

    /// Get the wrapped data.
    pub fn into_data(self) -> T {
        self.data
    }

    /// Get a reference to the wrapped data.
    pub fn data(&self) -> &T {
        &self.data
    }

    /// Check if the envelope is compatible with current versions.
    pub fn is_compatible(&self) -> bool {
        self.schema_version.is_compatible_with(&SchemaVersion::CURRENT)
            && self.interface_version.is_compatible_with(&InterfaceVersion::CURRENT)
    }
}

/// Serialize a value with envelope.
pub fn serialize_with_envelope<T: Serialize>(
    value: &T,
    format: SerializationFormat,
    config: &SerializationConfig,
) -> Result<Vec<u8>> {
    let envelope = SerializationEnvelope::new(value, format);
    serialize(&envelope, format, config)
}

/// Deserialize a value with envelope.
pub fn deserialize_with_envelope<T: for<'de> Deserialize<'de>>(
    bytes: &[u8],
    format: SerializationFormat,
) -> Result<T> {
    let envelope: SerializationEnvelope<T> = deserialize(bytes, format)?;

    if !envelope.is_compatible() {
        return Err(Error::version_incompatible(
            format!("{} / {}", envelope.schema_version, envelope.interface_version),
            format!("{} / {}", SchemaVersion::CURRENT, InterfaceVersion::CURRENT),
        ));
    }

    Ok(envelope.into_data())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    #[test]
    fn test_serialization_format() {
        assert_eq!(SerializationFormat::Json.name(), "json");
        assert_eq!(SerializationFormat::Json.extension(), "json");
        assert_eq!(SerializationFormat::Json.mime_type(), "application/json");
        assert!(SerializationFormat::Json.is_text());
        assert!(!SerializationFormat::Json.is_binary());

        assert_eq!(SerializationFormat::MessagePack.name(), "msgpack");
        assert!(SerializationFormat::MessagePack.is_binary());
    }

    #[test]
    fn test_serialization_format_from_str() {
        assert_eq!(SerializationFormat::from_str("json").unwrap(), SerializationFormat::Json);
        assert_eq!(SerializationFormat::from_str("jsonl").unwrap(), SerializationFormat::JsonLines);
        assert_eq!(
            SerializationFormat::from_str("msgpack").unwrap(),
            SerializationFormat::MessagePack
        );
        assert!(SerializationFormat::from_str("unknown").is_err());
    }

    #[test]
    fn test_serialization_config() {
        let config = SerializationConfig::default();
        assert_eq!(config.default_format, SerializationFormat::Json);
        assert!(config.pretty_print);
        assert!(config.include_schema_version);
        assert!(config.include_interface_version);
    }

    #[test]
    fn test_json_serializer() {
        let serializer = JsonSerializer::new();
        let value = serde_json::json!({"test": "value"});
        let bytes = serializer.serialize(&value).unwrap();
        let deserialized: serde_json::Value = serializer.deserialize(&bytes).unwrap();
        assert_eq!(value, deserialized);
        assert_eq!(serializer.format(), SerializationFormat::Json);
    }

    #[test]
    fn test_serialize_deserialize_json() {
        let config = SerializationConfig::default();
        let value = serde_json::json!({"test": "value"});

        let bytes = serialize(&value, SerializationFormat::Json, &config).unwrap();
        let deserialized: serde_json::Value =
            deserialize(&bytes, SerializationFormat::Json).unwrap();
        assert_eq!(value, deserialized);
    }

    #[test]
    fn test_serialization_envelope() {
        let value = serde_json::json!({"test": "value"});
        let envelope = SerializationEnvelope::new(value.clone(), SerializationFormat::Json);

        assert_eq!(envelope.schema_version, SchemaVersion::CURRENT);
        assert_eq!(envelope.interface_version, InterfaceVersion::CURRENT);
        assert_eq!(envelope.format, SerializationFormat::Json);
        assert!(envelope.is_compatible());
        assert_eq!(envelope.data, value);
    }

    #[test]
    fn test_serialize_deserialize_with_envelope() {
        let config = SerializationConfig::default();
        let value = serde_json::json!({"test": "value"});

        let bytes = serialize_with_envelope(&value, SerializationFormat::Json, &config).unwrap();
        let deserialized: serde_json::Value =
            deserialize_with_envelope(&bytes, SerializationFormat::Json).unwrap();

        assert_eq!(value, deserialized);
    }
}
