use crate::AI_PORT;
use crate::IMAGE_PORT;
use crate::SPEECH_PORT;
use std::net::SocketAddr;

use serde::{Deserialize, Serialize};

mod supervision;
pub use supervision::{ServiceFailure, ServiceFailureKind, ServicePhase, ServiceStatus};

pub const SERVICE_PROTOCOL_VERSION: u32 = 2;
pub const SERVICE_HEALTH_PATH: &str = "/health";
pub const SERVICE_ACQUIRE_PATH: &str = "/control/acquire";
pub const SERVICE_RELEASE_PATH: &str = "/control/release";
pub const SERVICE_SHUTDOWN_PATH: &str = "/control/shutdown";

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ServiceKind {
    Ai,
    Image,
    Speech,
}

impl ServiceKind {
    pub const fn port(self) -> u16 {
        match self {
            Self::Ai => AI_PORT,
            Self::Image => IMAGE_PORT,
            Self::Speech => SPEECH_PORT,
        }
    }

    pub fn is_managed_address(self, address: SocketAddr) -> bool {
        address == SocketAddr::from(([127, 0, 0, 1], self.port()))
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Ai => "ai",
            Self::Image => "image",
            Self::Speech => "speech",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ServiceApplication {
    Zipeek,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ServiceInstanceId(String);

impl ServiceInstanceId {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ServiceOwnerId(String);

impl ServiceOwnerId {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ServiceIdentity {
    pub application: ServiceApplication,
    pub kind: ServiceKind,
    pub version: String,
    pub protocol_version: u32,
    pub instance_id: ServiceInstanceId,
    pub process_id: u32,
    pub started_at_unix_ms: u64,
}

impl ServiceIdentity {
    pub fn is_compatible(&self, kind: ServiceKind) -> bool {
        self.application == ServiceApplication::Zipeek
            && self.kind == kind
            && self.version == env!("CARGO_PKG_VERSION")
            && self.protocol_version == SERVICE_PROTOCOL_VERSION
            && self.process_id != 0
            && self.started_at_unix_ms != 0
            && valid_instance_id(&self.instance_id.0)
    }
}

fn valid_instance_id(value: &str) -> bool {
    value.len() == 36 && value.bytes().enumerate().all(|(index, byte)| {
        if matches!(index, 8 | 13 | 18 | 23) {
            byte == b'-'
        } else {
            byte.is_ascii_hexdigit()
        }
    })
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ServiceHealthStatus {
    #[serde(rename = "ok")]
    Ready,
    Stopping,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum ServiceOwnership {
    Unmanaged,
    Managed { owner_id: ServiceOwnerId },
    Unavailable,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ServiceHealth {
    pub identity: ServiceIdentity,
    pub status: ServiceHealthStatus,
    pub backend: String,
    pub ownership: ServiceOwnership,
}

impl ServiceHealth {
    pub fn is_compatible_for(&self, kind: ServiceKind) -> bool {
        self.identity.is_compatible(kind)
            && !self.backend.trim().is_empty()
            && match &self.ownership {
                ServiceOwnership::Managed { owner_id } => valid_instance_id(owner_id.as_str()),
                _ => true,
            }
    }

    pub fn is_ready_for(&self, kind: ServiceKind) -> bool {
        self.status == ServiceHealthStatus::Ready && self.is_compatible_for(kind)
    }

    pub fn is_owned_by(&self, owner: &ServiceOwnerId) -> bool {
        matches!(&self.ownership, ServiceOwnership::Managed { owner_id } if owner_id == owner)
    }
}

#[cfg(all(feature = "native", not(target_arch = "wasm32")))]
mod lease;
#[cfg(all(feature = "native", not(target_arch = "wasm32")))]
mod control;
#[cfg(all(feature = "native", not(target_arch = "wasm32")))]
pub use control::ServiceControl;
#[cfg(all(feature = "native", not(target_arch = "wasm32")))]
pub use lease::{ServiceLease, ServiceLeaseError};
