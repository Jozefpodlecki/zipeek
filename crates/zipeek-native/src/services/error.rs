use serde::Serialize;
use std::error::Error as StdError;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result as FmtResult;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", content = "details", rename_all = "snake_case")]
pub enum ServiceError {
    UnknownService(String),
    StateTransition(String),
    NotOwned(String),
    PortOccupied(String),
    InvalidExecutablePath(String),
    ExecutableMissing(String),
    StartupTimeout(String),
    ProcessFailure(String),
    RegistryUnavailable,
    TaskFailure(String),
}

impl Display for ServiceError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> FmtResult {
        match self {
            Self::UnknownService(message)
            | Self::StateTransition(message)
            | Self::NotOwned(message)
            | Self::PortOccupied(message)
            | Self::InvalidExecutablePath(message)
            | Self::ExecutableMissing(message)
            | Self::StartupTimeout(message)
            | Self::ProcessFailure(message)
            | Self::TaskFailure(message) => formatter.write_str(message),
            Self::RegistryUnavailable => formatter.write_str("Service registry lock failed"),
        }
    }
}

impl StdError for ServiceError {}
