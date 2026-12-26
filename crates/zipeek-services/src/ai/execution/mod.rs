mod completion;
mod models;
mod provider;
mod realtime;
mod runtime;
mod scene;
mod sentence_assessment;
mod translation;

use crate::preferences::PreferencesStore;
use runtime::SessionCredentials;

use super::AiService;

pub use models::{
    AiConfiguration, AiConnectionTrace, AiTraceMessage, TranslationOutcome, TranslationTask,
};

#[derive(Clone, Debug, PartialEq)]
pub struct AiRuntime {
    capability: AiService,
    store: PreferencesStore,
    credentials: SessionCredentials,
    scene_json_debug: bool,
}

fn log_ai_failure(error: &AiFailure) {
    log::warn!(
        "Language AI failure class={:?} status={:?}",
        error.class,
        error.status
    );
}
use serde::Serialize;
use zipeek_ai_client::*;

use zipeek_ai_protocol::failure::*;

struct CompletionOptions<'a> {
    key: &'a str,
    format: Option<&'a ResponseFormat>,
    max_tokens: Option<u32>,
}

impl AiRuntime {
    async fn execute_completion<M: Serialize, F: FnMut(StreamUpdate)>(
        &self,
        endpoint: &str,
        model: &str,
        messages: Vec<M>,
        options: CompletionOptions<'_>,
        mut on_update: F,
    ) -> Result<String, AiFailure> {
        if model.trim().is_empty() || messages.is_empty() {
            return Err(AiFailure::new(
                AiFailureClass::Permanent,
                "AI generation requires a selected model and messages",
            ));
        }
        if self.capability.enabled() {
            let messages = messages
                .into_iter()
                .map(serde_json::to_value)
                .collect::<Result<Vec<_>, _>>()
                .map_err(|_| AiFailure::new(AiFailureClass::Permanent, "Invalid AI messages"))?;
            let schema = options
                .format
                .map(serde_json::to_value)
                .transpose()
                .map_err(|_| {
                    AiFailure::new(AiFailureClass::Permanent, "Invalid AI response schema")
                })?;
            let text = self
                .capability
                .complete(
                    endpoint,
                    model,
                    messages,
                    options.key,
                    schema,
                    options.max_tokens,
                )
                .await?;
            on_update(StreamUpdate::Content(text.clone()));
            Ok(text)
        } else {
            let client = AiClient::new(endpoint, model).map_err(|error| error.failure())?;
            client
                .complete_with_budget(
                    messages,
                    options.key,
                    options.format,
                    options.max_tokens,
                    on_update,
                )
                .await
                .map_err(|error| error.failure())
        }
    }
}
