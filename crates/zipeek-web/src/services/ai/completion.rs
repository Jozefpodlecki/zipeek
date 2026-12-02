use zipeek_ai_protocol::evaluation_json_schema;
use zipeek_ai_protocol::sentence_pair_json_schema;

use super::{AiRuntime, TranslationTask, native_ai};
use zipeek_ai_client::{AiClient, ResponseFormat, StreamUpdate};

impl AiRuntime {
    pub(crate) async fn complete_sentence_exercise(
        &self,
        endpoint: &str,
        model: &str,
        messages: Vec<serde_json::Value>,
        task: TranslationTask,
    ) -> Result<String, String> {
        if model.trim().is_empty() || messages.is_empty() {
            return Err("Sentence translation requires a selected AI model and messages".into());
        }
        if model == "local-gguf" {
            self.complete_realtime_translation(endpoint, messages, task)
                .await
        } else {
            self.complete(endpoint, model, messages).await
        }
    }

    pub(super) async fn native_or_web_complete<M: serde::Serialize>(
        &self,
        endpoint: &str,
        model: &str,
        messages: Vec<M>,
    ) -> Result<String, String> {
        if self.capability.enabled() {
            let values = messages
                .into_iter()
                .map(serde_json::to_value)
                .collect::<Result<Vec<_>, _>>()
                .map_err(|_| "Invalid native AI messages".to_owned())?;
            return native_ai::complete(
                &self.capability,
                endpoint,
                model,
                values,
                &self.key_for_endpoint(endpoint),
                None,
                None,
            )
            .await;
        }
        let client = AiClient::new(endpoint, model).map_err(|error| error.to_string())?;
        client
            .complete(messages, &self.key_for_endpoint(endpoint))
            .await
            .map_err(|error| error.to_string())
    }

    pub(crate) async fn complete(
        &self,
        endpoint: &str,
        model: &str,
        messages: Vec<serde_json::Value>,
    ) -> Result<String, String> {
        if model.trim().is_empty() {
            return Err("Choose an AI model in Settings before generating exercises".to_owned());
        }
        if messages.is_empty() {
            return Err("AI generation requires a request".to_owned());
        }
        self.native_or_web_complete(endpoint, model, messages).await
    }

    pub(crate) async fn complete_exercise_json(
        &self,
        endpoint: &str,
        model: &str,
        messages: Vec<serde_json::Value>,
        name: &str,
        schema_value: serde_json::Value,
        max_output_tokens: u32,
    ) -> Result<String, String> {
        if model.trim().is_empty() || messages.is_empty() {
            return Err("AI generation requires a selected model and messages".to_owned());
        }
        let schema = ResponseFormat::strict_schema(name, schema_value);
        let result = if self.capability.enabled() {
            native_ai::complete(
                &self.capability,
                endpoint,
                model,
                messages.clone(),
                &self.api_key_for_request(),
                serde_json::to_value(&schema).ok(),
                Some(max_output_tokens),
            )
            .await
        } else {
            let client = AiClient::new(endpoint, model).map_err(|error| error.to_string())?;
            client
                .complete_with_budget(
                    messages.clone(),
                    &self.api_key_for_request(),
                    Some(&schema),
                    Some(max_output_tokens),
                    |_| {},
                )
                .await
                .map_err(|error| error.to_string())
        };
        match result {
            Err(error) if structured_request_rejected(&error) => {
                self.native_or_web_complete(endpoint, model, messages).await
            }
            other => other,
        }
    }

    pub(crate) async fn complete_recognition(
        &self,
        endpoint: &str,
        model: &str,
        messages: Vec<serde_json::Value>,
    ) -> Result<String, String> {
        if self.capability.enabled() {
            return native_ai::complete(
                &self.capability,
                endpoint,
                model,
                messages,
                &self.api_key_for_request(),
                None,
                Some(1024),
            )
            .await;
        }
        let client = AiClient::new(endpoint, model).map_err(|error| error.to_string())?;
        client
            .complete_with_budget(
                messages,
                &self.api_key_for_request(),
                None,
                Some(1024),
                |_| {},
            )
            .await
            .map_err(|error| error.to_string())
    }

    pub(crate) async fn complete_with_updates<F>(
        &self,
        endpoint: &str,
        model: &str,
        messages: Vec<serde_json::Value>,
        on_update: F,
    ) -> Result<String, String>
    where
        F: FnMut(StreamUpdate),
    {
        if self.capability.enabled() {
            let text = self
                .native_or_web_complete(endpoint, model, messages)
                .await?;
            let mut on_update = on_update;
            on_update(StreamUpdate::Content(text.clone()));
            return Ok(text);
        }
        let client = AiClient::new(endpoint, model).map_err(|error| error.to_string())?;
        client
            .complete_with_updates(messages, &self.api_key_for_request(), on_update)
            .await
            .map_err(|error| error.to_string())
    }

    pub(crate) async fn complete_translation_with_updates<F>(
        &self,
        endpoint: &str,
        model: &str,
        messages: Vec<serde_json::Value>,
        evaluation: bool,
        mut on_update: F,
    ) -> Result<String, String>
    where
        F: FnMut(StreamUpdate),
    {
        let (name, schema_value) = if evaluation {
            ("translation_evaluation", evaluation_json_schema())
        } else {
            ("sentence_pair", sentence_pair_json_schema())
        };
        let schema = ResponseFormat::strict_schema(name, schema_value);
        let result = if self.capability.enabled() {
            native_ai::complete(
                &self.capability,
                endpoint,
                model,
                messages.clone(),
                &self.api_key_for_request(),
                serde_json::to_value(&schema).ok(),
                Some(256),
            )
            .await
            .map(|text| {
                on_update(StreamUpdate::Content(text.clone()));
                text
            })
        } else {
            let client = AiClient::new(endpoint, model).map_err(|error| error.to_string())?;
            client
                .complete_with_budget(
                    messages.clone(),
                    &self.api_key_for_request(),
                    Some(&schema),
                    Some(256),
                    |update| on_update(update),
                )
                .await
                .map_err(|error| error.to_string())
        };
        match result {
            Err(error) if structured_request_rejected(&error) => {
                self.complete_with_updates(endpoint, model, messages, |update| on_update(update))
                    .await
            }
            other => other,
        }
    }

    pub(crate) async fn complete_with_progress<F>(
        &self,
        endpoint: &str,
        model: &str,
        messages: Vec<serde_json::Value>,
        on_delta: F,
    ) -> Result<String, String>
    where
        F: FnMut(&str),
    {
        if self.capability.enabled() {
            let text = self
                .native_or_web_complete(endpoint, model, messages)
                .await?;
            let mut on_delta = on_delta;
            on_delta(&text);
            return Ok(text);
        }
        let client = AiClient::new(endpoint, model).map_err(|error| error.to_string())?;
        client
            .complete_streaming(messages, &self.api_key_for_request(), on_delta)
            .await
            .map_err(|error| error.to_string())
    }
}

pub(super) fn structured_request_rejected(error: &str) -> bool {
    error.contains("HTTP 400") || error.contains("HTTP 422")
}

#[cfg(test)]
mod structured_fallback_tests {
    use super::structured_request_rejected;
    #[test]
    fn only_schema_rejections_trigger_plain_translation_retry() {
        assert!(structured_request_rejected(
            "AI request rejected (HTTP 400)"
        ));
        assert!(structured_request_rejected("HTTP 422"));
        assert!(!structured_request_rejected("HTTP 401"));
        assert!(!structured_request_rejected("HTTP 429"));
        assert!(!structured_request_rejected("timed out"));
    }
}
