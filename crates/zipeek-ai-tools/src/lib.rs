mod context;
mod outcome;
mod schema;
mod session;

pub use outcome::{ToolOutcome, ToolRejection};
pub use schema::{validate_schema, validate_value};
pub use session::{
    ToolCancellation, ToolExecutionLimits, ToolRegistry, ToolRunRegistration, ToolSessionOptions,
    ToolSessionRequest, ToolSessionResult, ToolSessionTermination,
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
        session::run_session(
            &self.0,
            request,
            cancellation,
            deadline,
            session::CompletionPolicy::FinalText,
            validate_final,
        )
        .await
    }

    pub async fn collect_evidence<D>(
        &self,
        request: ToolSessionRequest<'_>,
        cancellation: ToolRunRegistration,
        deadline: D,
    ) -> Result<ToolSessionResult<()>, AiClientError>
    where
        D: Future<Output = ()>,
    {
        session::run_session(
            &self.0,
            request,
            cancellation,
            deadline,
            session::CompletionPolicy::Evidence,
            |_| Ok(()),
        )
        .await
    }

    /// Collect optional read-only evidence when the caller already owns the primary
    /// evidence. A clean stop before any invocation is a typed, empty outcome;
    /// transport failures and rejected-only sessions remain errors.
    pub async fn collect_supplementary_evidence<D>(
        &self,
        request: ToolSessionRequest<'_>,
        cancellation: ToolRunRegistration,
        deadline: D,
    ) -> Result<ToolSessionResult<()>, AiClientError>
    where
        D: Future<Output = ()>,
    {
        session::run_session(
            &self.0,
            request,
            cancellation,
            deadline,
            session::CompletionPolicy::SupplementaryEvidence,
            |_| Ok(()),
        )
        .await
    }
}
