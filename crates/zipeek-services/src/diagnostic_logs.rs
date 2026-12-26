use crate::*;
use serde::Deserialize;

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct LogRecord {
    pub timestamp: String,
    pub level: String,
    pub target: String,
    pub message: String,
    pub fields: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct LogSnapshot {
    pub directory: String,
    pub filename: Option<String>,
    pub records: Vec<LogRecord>,
    pub truncated: bool,
    pub notice: Option<String>,
}

#[derive(Clone)]
pub struct DiagnosticLogService(AppServices);

impl DiagnosticLogService {
    pub async fn snapshot(&self) -> Result<LogSnapshot, ServiceError> {
        Ok(self
            .0
            .desktop_native()?
            .invoke("diagnostic_logs", &())
            .await?)
    }
}

impl AppServices {
    pub fn diagnostic_logs(&self) -> DiagnosticLogService {
        DiagnosticLogService(self.clone())
    }
}
