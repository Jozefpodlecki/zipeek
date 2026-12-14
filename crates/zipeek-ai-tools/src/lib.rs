use session::CompletionPolicy;
mod context;
mod outcome;
mod schema;
mod session;

pub use outcome::{ToolOutcome, ToolRejection};
pub use schema::{validate_schema, validate_value};
pub use session::{
    ToolCancellation, ToolExecutionLimits, ToolRegistry, ToolRunRegistration, ToolSessionEvent,
    ToolSessionObserver, ToolSessionOptions, ToolSessionRequest, ToolSessionResult,
    ToolSessionTermination,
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
            CompletionPolicy::FinalText,
            validate_final,
            None,
        )
        .await
    }

    pub async fn run_observed<T, F, D>(
        &self,
        request: ToolSessionRequest<'_>,
        cancellation: ToolRunRegistration,
        deadline: D,
        validate_final: F,
        observer: ToolSessionObserver,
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
            CompletionPolicy::FinalText,
            validate_final,
            Some(observer),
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
            CompletionPolicy::Evidence,
            |_| Ok(()),
            None,
        )
        .await
    }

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
            CompletionPolicy::SupplementaryEvidence,
            |_| Ok(()),
            None,
        )
        .await
    }
}
