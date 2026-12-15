//! Core interface definitions for Maemstorm utilities.
//!
//! This module defines the standard interfaces that all Maemstorm utilities
//! must implement to participate in the ecosystem.

pub mod capability;
pub mod request;
pub mod response;
pub mod utility;

pub use capability::{Capability, CapabilitySet};
pub use request::{Request, RequestContext, RequestId};
pub use response::{OperationStatus, Response, ResponseMeta, ResponseEnvelope};
pub use utility::{Utility, UtilityId, UtilityInfo};
