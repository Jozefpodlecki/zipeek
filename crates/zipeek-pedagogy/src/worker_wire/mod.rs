use serde::{Deserialize, Serialize};
use std::error::Error as StdError;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result as FmtResult;

use crate::learning::analysis::{AnalysisFailure, ItemAnalysis, ItemEvidence};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct RequestId(pub u32);

#[derive(Debug, Serialize, Deserialize)]
pub struct WorkerRequest {
    pub correlation_id: RequestId,
    pub command: WorkerCommand,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum WorkerCommand {
    Analyze {
        as_of_utc_ms: i64,
        items: Vec<ItemEvidence>,
    },
    GetHealth,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum WorkerOutput {
    Analyzed { items: Vec<ItemAnalysis> },
    Healthy,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "message", rename_all = "snake_case")]
pub enum WorkerFailure {
    InvalidRequest(String),
    Analysis(AnalysisFailure),
}

impl Display for WorkerFailure {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> FmtResult {
        match self {
            Self::InvalidRequest(message) => formatter.write_str(message),
            Self::Analysis(error) => Display::fmt(error, formatter),
        }
    }
}

impl StdError for WorkerFailure {}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkerResponse {
    pub correlation_id: Option<RequestId>,
    pub outcome: Result<WorkerOutput, WorkerFailure>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "kind", content = "payload", rename_all = "snake_case")]
pub enum WorkerMessage {
    Ready,
    Response(WorkerResponse),
}
