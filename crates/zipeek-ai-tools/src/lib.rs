mod schema;
mod session;

pub use schema::{validate_schema, validate_value};
pub use session::{
    ToolCancellation, ToolExecutionLimits, ToolRegistry, ToolRunRegistration, ToolSessionRequest,
    ToolSessionResult,
};
use std::future::Future;
use zipeek_ai_client::{AiClient, AiClientError};

#[derive(Clone)]
pub struct ToolExecutor(AiClient);

impl ToolExecutor {
    pub fn new(client: AiClient) -> Self {
        Self(client)
    }

    pub async fn run<T, F, D>(
        &self,
        request: ToolSessionRequest<'_>,
        cancellation: ToolRunRegistration,
        deadline: D,
        validate_final: F,
    ) -> Result<ToolSessionResult<T>, AiClientError>
    where
        F: FnOnce(&str) -> Result<T, AiClientError>,
        D: Future<Output = ()>,
    {
        session::run_session(&self.0, request, cancellation, deadline, validate_final).await
    }
}
