use super::CompletionOptions;
use super::*;
use zipeek_ai_client::{connectivity_messages, discover_models as discover_provider_models};
use zipeek_ai_protocol::failure::AiFailure;

impl AiRuntime {
    pub async fn test_connection_details_with_key(
        &self,
        url: &str,
        model: &str,
        key: &str,
    ) -> Result<AiConnectionTrace, AiFailure> {
        let messages = connectivity_messages();
        let reply = self
            .execute_completion(
                url,
                model,
                messages.clone(),
                CompletionOptions {
                    key,
                    format: None,
                    max_tokens: None,
                },
                |_| {},
            )
            .await?;
        Ok(AiConnectionTrace {
            model: model.to_owned(),
            messages: messages
                .into_iter()
                .map(|message| AiTraceMessage {
                    role: format!("{:?}", message.role).to_lowercase(),
                    content: message.content,
                })
                .collect(),
            truncated: reply.chars().count() > 600,
            reply: reply.chars().take(600).collect(),
        })
    }

    pub async fn discover_models(&self, url: &str) -> Result<Vec<String>, AiFailure> {
        self.discover_models_with_key(url, &self.key_for_endpoint(url))
            .await
    }

    pub async fn discover_models_with_key(
        &self,
        url: &str,
        key: &str,
    ) -> Result<Vec<String>, AiFailure> {
        if self.capability.enabled() {
            self.capability.models(url, key).await
        } else {
            discover_provider_models(url, key)
                .await
                .map_err(|error| error.failure())
        }
    }
}
