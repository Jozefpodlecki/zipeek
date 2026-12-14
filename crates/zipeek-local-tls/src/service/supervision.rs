use serde::{Deserialize, Serialize};

use super::{ServiceHealth, ServiceKind};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ServicePhase {
    Stopped,
    Starting,
    Running,
    Stopping,
    Failed,
    External,
    Reconnected,
    Unreachable,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ServiceFailureKind {
    Start,
    Stop,
    Exit,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServiceFailure {
    pub kind: ServiceFailureKind,
    pub details: String,
}

impl ServiceFailure {
    pub fn new(kind: ServiceFailureKind, details: String) -> Self {
        Self { kind, details }
    }

    pub fn summary(&self) -> &str {
        self.details.lines().next().unwrap_or_default()
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServiceStatus {
    pub service: ServiceKind,
    pub label: String,
    pub phase: ServicePhase,
    pub running: bool,
    pub healthy: bool,
    pub owned: bool,
    pub pid: Option<u32>,
    pub model_path: Option<String>,
    pub message: String,
    pub failure: Option<ServiceFailure>,
    pub health: Option<ServiceHealth>,
    pub acquisition_error: Option<String>,
    pub executable: Option<String>,
}

impl ServiceStatus {
    pub fn can_start(&self) -> bool {
        matches!(self.phase, ServicePhase::Stopped | ServicePhase::Failed)
            && !self.owned
            && !self.healthy
    }

    pub fn can_stop(&self) -> bool {
        self.owned
            && matches!(self.phase, ServicePhase::Running | ServicePhase::Reconnected | ServicePhase::Unreachable)
    }
}
