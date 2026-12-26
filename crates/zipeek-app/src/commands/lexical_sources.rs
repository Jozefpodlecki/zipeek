use serde::Serialize;
use std::time::Instant;
use tauri::{State, command};
use tracing::{info, warn};
use zipeek_lexical_sources::*;
use zipeek_native::lexical_sources::NativeLexicalSources;

#[command]
pub async fn lexical_sources_status(
    service: State<'_, NativeLexicalSources>,
) -> Result<SourceStatus, String> {
    service
        .sources()?
        .status()
        .await
        .map_err(|error| error.to_string())
}

#[command]
pub async fn lexical_sources_prepare_kaikki(
    service: State<'_, NativeLexicalSources>,
) -> Result<IndexManifest, String> {
    service
        .sources()?
        .prepare_kaikki()
        .await
        .map_err(|error| error.to_string())
}

#[derive(Serialize)]
pub struct LookupCommandError {
    kind: &'static str,
    details: String,
}

impl From<SourceError> for LookupCommandError {
    fn from(error: SourceError) -> Self {
        Self {
            kind: error.diagnostic_kind(),
            details: error.to_string(),
        }
    }
}

#[command]
pub async fn lexical_sources_lookup(
    request: LookupRequest,
    service: State<'_, NativeLexicalSources>,
) -> Result<Evidence, LookupCommandError> {
    let sources = service.sources().map_err(|details| LookupCommandError {
        kind: "source_unavailable",
        details,
    })?;
    let provider = request.provider;
    let started = Instant::now();
    match sources.lookup(request).await {
        Ok(evidence) => {
            info!(
                ?provider,
                elapsed_ms = started.elapsed().as_millis() as u64,
                records = evidence.entries.len(),
                event = "provider_lookup_completed"
            );
            Ok(evidence)
        }
        Err(error) => {
            let status = match &error {
                SourceError::Http(status) => Some(*status),
                _ => None,
            };
            let retry_after_seconds = match &error {
                SourceError::RateLimited(seconds) => Some(*seconds),
                _ => None,
            };
            warn!(
                ?provider,
                elapsed_ms = started.elapsed().as_millis() as u64,
                failure_class = error.diagnostic_kind(),
                ?status,
                ?retry_after_seconds,
                event = "provider_lookup_failed"
            );
            Err(error.into())
        }
    }
}

#[command]
pub async fn lexical_sources_set_remote_enabled(
    provider: Provider,
    enabled: bool,
    service: State<'_, NativeLexicalSources>,
) -> Result<bool, String> {
    service.set_remote_enabled(provider, enabled).await
}
