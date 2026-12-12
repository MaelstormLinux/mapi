    //! Standardized error representations for Maemstorm utilities.
//!
//! This module provides consistent error types with machine-readable codes
//! and human-readable messages, without exposing sensitive information.

use crate::versioning::InterfaceVersion;
use mcore::error::Error as McoreError;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;
use thiserror::Error;

/// Machine-readable error codes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    /// The request was malformed or invalid.
    InvalidRequest,
    /// The requested operation is not supported.
    UnsupportedOperation,
    /// The requested resource was not found.
    NotFound,
    /// Permission denied for the requested operation.
    PermissionDenied,
    /// Validation failed for the provided data.
    ValidationFailed,
    /// An internal error occurred.
    InternalError,
    /// Interface version incompatibility.
    VersionIncompatible,
    /// The requested capability is not available.
    CapabilityNotAvailable,
    /// The utility is not initialized.
    NotInitialized,
    /// The utility is shutting down.
    ShuttingDown,
    /// Request timed out.
    Timeout,
    /// Resource exhausted (rate limit, quota, etc.).
    ResourceExhausted,
    /// Conflict with existing resource.
    Conflict,
    /// Precondition failed.
    PreconditionFailed,
    /// Data integrity verification failed.
    IntegrityFailure,
    /// Serialization/deserialization error.
    SerializationError,
    /// Schema validation error.
    SchemaValidationError,
    /// Dependency unavailable.
    DependencyUnavailable,
    /// Configuration error.
    ConfigurationError,
    /// Unknown error.
    Unknown,
}

impl fmt::Display for ErrorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            ErrorCode::InvalidRequest => "invalid_request",
            ErrorCode::UnsupportedOperation => "unsupported_operation",
            ErrorCode::NotFound => "not_found",
            ErrorCode::PermissionDenied => "permission_denied",
            ErrorCode::ValidationFailed => "validation_failed",
            ErrorCode::InternalError => "internal_error",
            ErrorCode::VersionIncompatible => "version_incompatible",
            ErrorCode::CapabilityNotAvailable => "capability_not_available",
            ErrorCode::NotInitialized => "not_initialized",
            ErrorCode::ShuttingDown => "shutting_down",
            ErrorCode::Timeout => "timeout",
            ErrorCode::ResourceExhausted => "resource_exhausted",
            ErrorCode::Conflict => "conflict",
            ErrorCode::PreconditionFailed => "precondition_failed",
            ErrorCode::IntegrityFailure => "integrity_failure",
            ErrorCode::SerializationError => "serialization_error",
            ErrorCode::SchemaValidationError => "schema_validation_error",
            ErrorCode::DependencyUnavailable => "dependency_unavailable",
            ErrorCode::ConfigurationError => "configuration_error",
            ErrorCode::Unknown => "unknown",
        };
        write!(f, "{}", s)
    }
}

impl std::str::FromStr for ErrorCode {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "invalid_request" => Ok(ErrorCode::InvalidRequest),
            "unsupported_operation" => Ok(ErrorCode::UnsupportedOperation),
            "not_found" => Ok(ErrorCode::NotFound),
            "permission_denied" => Ok(ErrorCode::PermissionDenied),
            "validation_failed" => Ok(ErrorCode::ValidationFailed),
            "internal_error" => Ok(ErrorCode::InternalError),
            "version_incompatible" => Ok(ErrorCode::VersionIncompatible),
            "capability_not_available" => Ok(ErrorCode::CapabilityNotAvailable),
            "not_initialized" => Ok(ErrorCode::NotInitialized),
            "shutting_down" => Ok(ErrorCode::ShuttingDown),
            "timeout" => Ok(ErrorCode::Timeout),
            "resource_exhausted" => Ok(ErrorCode::ResourceExhausted),
            "conflict" => Ok(ErrorCode::Conflict),
            "precondition_failed" => Ok(ErrorCode::PreconditionFailed),
            "integrity_failure" => Ok(ErrorCode::IntegrityFailure),
            "serialization_error" => Ok(ErrorCode::SerializationError),
            "schema_validation_error" => Ok(ErrorCode::SchemaValidationError),
            "dependency_unavailable" => Ok(ErrorCode::DependencyUnavailable),
            "configuration_error" => Ok(ErrorCode::ConfigurationError),
            "unknown" => Ok(ErrorCode::Unknown),
            _ => Err(format!("unknown error code: {}", s)),
        }
    }
}

/// Standardized error type for mapi.
#[derive(Debug, Error, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Error {
    /// Invalid request.
    #[error("invalid request: {message}")]
    InvalidRequest {
        /// Human-readable error message.
        message: String,
    },

    /// Unsupported operation.
    #[error("unsupported operation: {operation}")]
    UnsupportedOperation {
        /// The operation that is not supported.
        operation: String,
    },

    /// Resource not found.
    #[error("not found: {resource_type} with id {resource_id}")]
    NotFound {
        /// Type of resource.
        resource_type: String,
        /// Resource identifier.
        resource_id: String,
    },

    /// Permission denied.
    #[error("permission denied: {message}")]
    PermissionDenied {
        /// Human-readable error message.
        message: String,
    },

    /// Validation failed.
    #[error("validation failed: {message}")]
    ValidationFailed {
        /// Human-readable error message.
        message: String,
        /// Validation errors details.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        details: Vec<ValidationDetail>,
    },

    /// Internal error.
    #[error("internal error: {message}")]
    InternalError {
        /// Human-readable error message.
        message: String,
    },

    /// Version incompatibility.
    #[error("version incompatible: expected {expected}, got {actual}")]
    VersionIncompatible {
        /// Expected version.
        expected: String,
        /// Actual version.
        actual: String,
        /// Interface version if applicable.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        interface_version: Option<InterfaceVersion>,
    },

    /// Capability not available.
    #[error("capability not available: {capability}")]
    CapabilityNotAvailable {
        /// The capability that is not available.
        capability: String,
    },

    /// Not initialized.
    #[error("not initialized: {message}")]
    NotInitialized {
        /// Human-readable error message.
        message: String,
    },

    /// Shutting down.
    #[error("shutting down: {message}")]
    ShuttingDown {
        /// Human-readable error message.
        message: String,
    },

    /// Timeout.
    #[error("timeout: {message}")]
    Timeout {
        /// Human-readable error message.
        message: String,
        /// Timeout duration in milliseconds.
        timeout_ms: u64,
    },

    /// Resource exhausted.
    #[error("resource exhausted: {resource}")]
    ResourceExhausted {
        /// The resource that was exhausted.
        resource: String,
        /// Retry after milliseconds (if applicable).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        retry_after_ms: Option<u64>,
    },

    /// Conflict.
    #[error("conflict: {message}")]
    Conflict {
        /// Human-readable error message.
        message: String,
        /// Conflicting resource ID (if applicable).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        resource_id: Option<String>,
    },

    /// Precondition failed.
    #[error("precondition failed: {message}")]
    PreconditionFailed {
        /// Human-readable error message.
        message: String,
    },

    /// Integrity failure.
    #[error("integrity failure: expected {expected}, got {actual}")]
    IntegrityFailure {
        /// Expected value.
        expected: String,
        /// Actual value.
        actual: String,
    },

    /// Serialization error.
    #[error("serialization error: {message}")]
    SerializationError {
        /// Human-readable error message.
        message: String,
    },

    /// Schema validation error.
    #[error("schema validation error: {message}")]
    SchemaValidationError {
        /// Human-readable error message.
        message: String,
    },

    /// Dependency unavailable.
    #[error("dependency unavailable: {dependency}")]
    DependencyUnavailable {
        /// The unavailable dependency.
        dependency: String,
    },

    /// Configuration error.
    #[error("configuration error: {message}")]
    ConfigurationError {
        /// Human-readable error message.
        message: String,
    },

    /// Wrapped mcore error.
    #[error("mcore error: {0}")]
    Mcore(String),

    /// Generic error.
    #[error("{0}")]
    Other(String),
}

/// Validation error detail.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ValidationDetail {
    /// Field that failed validation.
    pub field: String,
    /// Validation rule that failed.
    pub rule: String,
    /// Expected value or format.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected: Option<String>,
    /// Actual value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub actual: Option<String>,
    /// Human-readable message.
    pub message: String,
}

impl Error {
    /// Create an invalid request error.
    pub fn invalid_request(message: impl Into<String>) -> Self {
        Self::InvalidRequest {
            message: message.into(),
        }
    }

    /// Create an unsupported operation error.
    pub fn unsupported_operation(operation: impl Into<String>) -> Self {
        Self::UnsupportedOperation {
            operation: operation.into(),
        }
    }

    /// Create a not found error.
    pub fn not_found(resource_type: impl Into<String>, resource_id: impl Into<String>) -> Self {
        Self::NotFound {
            resource_type: resource_type.into(),
            resource_id: resource_id.into(),
        }
    }

    /// Create a permission denied error.
    pub fn permission_denied(message: impl Into<String>) -> Self {
        Self::PermissionDenied {
            message: message.into(),
        }
    }

    /// Create a validation failed error.
    pub fn validation_failed(message: impl Into<String>) -> Self {
        Self::ValidationFailed {
            message: message.into(),
            details: Vec::new(),
        }
    }

    /// Create a validation failed error with details.
    pub fn validation_failed_with_details(
        message: impl Into<String>,
        details: Vec<ValidationDetail>,
    ) -> Self {
        Self::ValidationFailed {
            message: message.into(),
            details,
        }
    }

    /// Create an internal error.
    pub fn internal_error(message: impl Into<String>) -> Self {
        Self::InternalError {
            message: message.into(),
        }
    }

    /// Create a version incompatible error.
    pub fn version_incompatible(expected: impl Into<String>, actual: impl Into<String>) -> Self {
        Self::VersionIncompatible {
            expected: expected.into(),
            actual: actual.into(),
            interface_version: None,
        }
    }

    /// Create a version incompatible error with interface version.
    pub fn version_incompatible_with_interface(
        expected: impl Into<String>,
        actual: impl Into<String>,
        interface_version: InterfaceVersion,
    ) -> Self {
        Self::VersionIncompatible {
            expected: expected.into(),
            actual: actual.into(),
            interface_version: Some(interface_version),
        }
    }

    /// Create a capability not available error.
    pub fn capability_not_available(capability: impl Into<String>) -> Self {
        Self::CapabilityNotAvailable {
            capability: capability.into(),
        }
    }

    /// Create a not initialized error.
    pub fn not_initialized(message: impl Into<String>) -> Self {
        Self::NotInitialized {
            message: message.into(),
        }
    }

    /// Create a shutting down error.
    pub fn shutting_down(message: impl Into<String>) -> Self {
        Self::ShuttingDown {
            message: message.into(),
        }
    }

    /// Create a timeout error.
    pub fn timeout(message: impl Into<String>, timeout_ms: u64) -> Self {
        Self::Timeout {
            message: message.into(),
            timeout_ms,
        }
    }

    /// Create a resource exhausted error.
    pub fn resource_exhausted(resource: impl Into<String>) -> Self {
        Self::ResourceExhausted {
            resource: resource.into(),
            retry_after_ms: None,
        }
    }

    /// Create a resource exhausted error with retry info.
    pub fn resource_exhausted_with_retry(
        resource: impl Into<String>,
        retry_after_ms: u64,
    ) -> Self {
        Self::ResourceExhausted {
            resource: resource.into(),
            retry_after_ms: Some(retry_after_ms),
        }
    }

    /// Create a conflict error.
    pub fn conflict(message: impl Into<String>) -> Self {
        Self::Conflict {
            message: message.into(),
            resource_id: None,
        }
    }

    /// Create a conflict error with resource ID.
    pub fn conflict_with_id(message: impl Into<String>, resource_id: impl Into<String>) -> Self {
        Self::Conflict {
            message: message.into(),
            resource_id: Some(resource_id.into()),
        }
    }

    /// Create a precondition failed error.
    pub fn precondition_failed(message: impl Into<String>) -> Self {
        Self::PreconditionFailed {
            message: message.into(),
        }
    }

    /// Create an integrity failure error.
    pub fn integrity_failure(expected: impl Into<String>, actual: impl Into<String>) -> Self {
        Self::IntegrityFailure {
            expected: expected.into(),
            actual: actual.into(),
        }
    }

    /// Create a serialization error.
    pub fn serialization_error(message: impl Into<String>) -> Self {
        Self::SerializationError {
            message: message.into(),
        }
    }

    /// Create a schema validation error.
    pub fn schema_validation_error(message: impl Into<String>) -> Self {
        Self::SchemaValidationError {
            message: message.into(),
        }
    }

    /// Create a dependency unavailable error.
    pub fn dependency_unavailable(dependency: impl Into<String>) -> Self {
        Self::DependencyUnavailable {
            dependency: dependency.into(),
        }
    }

    /// Create a configuration error.
    pub fn configuration_error(message: impl Into<String>) -> Self {
        Self::ConfigurationError {
            message: message.into(),
        }
    }

    /// Create a generic error.
    pub fn other(message: impl Into<String>) -> Self {
        Self::Other(message.into())
    }

    /// Get the error code for this error.
    pub fn code(&self) -> ErrorCode {
        match self {
            Error::InvalidRequest { .. } => ErrorCode::InvalidRequest,
            Error::UnsupportedOperation { .. } => ErrorCode::UnsupportedOperation,
            Error::NotFound { .. } => ErrorCode::NotFound,
            Error::PermissionDenied { .. } => ErrorCode::PermissionDenied,
            Error::ValidationFailed { .. } => ErrorCode::ValidationFailed,
            Error::InternalError { .. } => ErrorCode::InternalError,
            Error::VersionIncompatible { .. } => ErrorCode::VersionIncompatible,
            Error::CapabilityNotAvailable { .. } => ErrorCode::CapabilityNotAvailable,
            Error::NotInitialized { .. } => ErrorCode::NotInitialized,
            Error::ShuttingDown { .. } => ErrorCode::ShuttingDown,
            Error::Timeout { .. } => ErrorCode::Timeout,
            Error::ResourceExhausted { .. } => ErrorCode::ResourceExhausted,
            Error::Conflict { .. } => ErrorCode::Conflict,
            Error::PreconditionFailed { .. } => ErrorCode::PreconditionFailed,
            Error::IntegrityFailure { .. } => ErrorCode::IntegrityFailure,
            Error::SerializationError { .. } => ErrorCode::SerializationError,
            Error::SchemaValidationError { .. } => ErrorCode::SchemaValidationError,
            Error::DependencyUnavailable { .. } => ErrorCode::DependencyUnavailable,
            Error::ConfigurationError { .. } => ErrorCode::ConfigurationError,
            Error::Mcore(_) => mcore_error_code_static(),
            Error::Other(_) => ErrorCode::Unknown,
        }
    }

    /// Check if this error is retryable.
    pub fn is_retryable(&self) -> bool {
        matches!(
            self,
            Error::Timeout { .. }
                | Error::ResourceExhausted { .. }
                | Error::DependencyUnavailable { .. }
                | Error::InternalError { .. }
        )
    }

    /// Convert to response parts for error responses.
    pub fn to_response_parts(&self) -> (ErrorCode, String, Option<serde_json::Value>, bool) {
        let code = self.code();
        let message = self.to_string();
        let details = serde_json::to_value(self).ok();
        let retryable = self.is_retryable();
        (code, message, details, retryable)
    }
}

/// Convert mcore error to mapi error code (static version).
fn mcore_error_code_static() -> ErrorCode {
    ErrorCode::ValidationFailed
}

/// Result type alias for mapi operations.
pub type Result<T> = std::result::Result<T, Error>;

impl From<validator::ValidationErrors> for Error {
    fn from(err: validator::ValidationErrors) -> Self {
        let details: Vec<ValidationDetail> = err
            .field_errors()
            .iter()
            .flat_map(|(field, errors)| {
                errors.iter().map(move |e| ValidationDetail {
                    field: field.to_string(),
                    rule: e.code.to_string(),
                    expected: None,
                    actual: None,
                    message: e.message.as_ref().map(|m| m.to_string()).unwrap_or_default(),
                })
            })
            .collect();
        Self::validation_failed_with_details("validation failed", details)
    }
}

impl From<serde_json::Error> for Error {
    fn from(err: serde_json::Error) -> Self {
        Self::serialization_error(err.to_string())
    }
}

impl From<std::io::Error> for Error {
    fn from(err: std::io::Error) -> Self {
        Self::internal_error(err.to_string())
    }
}

impl From<McoreError> for Error {
    fn from(err: McoreError) -> Self {
        Self::Mcore(err.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    #[test]
    fn test_error_code_display() {
        assert_eq!(ErrorCode::InvalidRequest.to_string(), "invalid_request");
        assert_eq!(ErrorCode::NotFound.to_string(), "not_found");
        assert_eq!(ErrorCode::InternalError.to_string(), "internal_error");
    }

    #[test]
    fn test_error_code_from_str() {
        assert_eq!(
            ErrorCode::from_str("invalid_request").unwrap(),
            ErrorCode::InvalidRequest
        );
        assert_eq!(
            ErrorCode::from_str("not_found").unwrap(),
            ErrorCode::NotFound
        );
        assert!(ErrorCode::from_str("unknown_code").is_err());
    }

    #[test]
    fn test_error_creation() {
        let err = Error::invalid_request("test");
        assert_eq!(err.code(), ErrorCode::InvalidRequest);

        let err = Error::not_found("Entity", "123");
        assert_eq!(err.code(), ErrorCode::NotFound);

        let err = Error::validation_failed("test");
        assert_eq!(err.code(), ErrorCode::ValidationFailed);

        let err = Error::internal_error("test");
        assert_eq!(err.code(), ErrorCode::InternalError);

        let err = Error::version_incompatible("1.0", "2.0");
        assert_eq!(err.code(), ErrorCode::VersionIncompatible);

        let err = Error::capability_not_available("test");
        assert_eq!(err.code(), ErrorCode::CapabilityNotAvailable);
    }

    #[test]
    fn test_error_retryable() {
        let err = Error::timeout("test", 1000);
        assert!(err.is_retryable());

        let err = Error::resource_exhausted("test");
        assert!(err.is_retryable());

        let err = Error::internal_error("test");
        assert!(err.is_retryable());

        let err = Error::invalid_request("test");
        assert!(!err.is_retryable());

        let err = Error::not_found("Entity", "123");
        assert!(!err.is_retryable());
    }

    #[test]
    fn test_error_to_response_parts() {
        let err = Error::invalid_request("test message");
        let (code, message, details, retryable) = err.to_response_parts();
        assert_eq!(code, ErrorCode::InvalidRequest);
        assert_eq!(message, "invalid request: test message");
        assert!(details.is_some());
        assert!(!retryable);
    }

    #[test]
    fn test_validation_detail() {
        let detail = ValidationDetail {
            field: "name".to_string(),
            rule: "length".to_string(),
            expected: Some("min 3 chars".to_string()),
            actual: Some("ab".to_string()),
            message: "name too short".to_string(),
        };
        let json = serde_json::to_string(&detail).unwrap();
        let deserialized: ValidationDetail = serde_json::from_str(&json).unwrap();
        assert_eq!(detail, deserialized);
    }

    #[test]
    fn test_mcore_error_conversion() {
        let mcore_err = McoreError::invalid_entity("test");
        let err: Error = mcore_err.into();
        assert_eq!(err.code(), ErrorCode::ValidationFailed);
    }

    #[test]
    fn test_error_serialization() {
        let err = Error::not_found("Entity", "ent_123");
        let json = serde_json::to_string(&err).unwrap();
        let deserialized: Error = serde_json::from_str(&json).unwrap();
        assert_eq!(err.code(), deserialized.code());
    }
}