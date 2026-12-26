use super::CompletionOptions;
use serde::Serialize;
use serde_json::Value;
use zipeek_ai_client::*;
use zipeek_ai_protocol::failure::AiFailure;
use zipeek_ai_protocol::*;

use super::*;

impl AiRuntime {
    pub async fn complete<M: Serialize>(
        &self,
        endpoint: &str,
        model: &str,
        messages: Vec<M>,
    ) -> Result<String, AiFailure> {
        self.execute_completion(
            endpoint,
            model,
            messages,
            CompletionOptions {
                key: &self.key_for_endpoint(endpoint),
                format: None,
                max_tokens: None,
            },
            |_| {},
        )
        .await
    }

    pub async fn complete_sentence_exercise(
        &self,
        endpoint: &str,
        model: &str,
        messages: Vec<Value>,
        task: TranslationTask,
    ) -> Result<String, AiFailure> {
        if model == "local-gguf" {
            self.complete_realtime_translation(endpoint, messages, task)
                .await
        } else {
            self.complete(endpoint, model, messages).await
        }
    }

    pub async fn complete_exercise_json(
        &self,
        endpoint: &str,
        model: &str,
        messages: Vec<Value>,
        name: &str,
        schema_value: Value,
        max_output_tokens: u32,
    ) -> Result<String, AiFailure> {
        let schema = ResponseFormat::strict_schema(name, schema_value);
        let result = self
            .execute_completion(
                endpoint,
                model,
                messages.clone(),
                CompletionOptions {
                    key: &self.key_for_endpoint(endpoint),
                    format: Some(&schema),
                    max_tokens: Some(max_output_tokens),
                },
                |_| {},
            )
            .await;
        match result {
            Err(error) if error.structured_request_rejected() => {
                self.complete(endpoint, model, messages).await
            }
            other => other,
        }
    }

    pub async fn complete_recognition(
        &self,
        endpoint: &str,
        model: &str,
        messages: Vec<Value>,
    ) -> Result<String, AiFailure> {
        self.execute_completion(
            endpoint,
            model,
            messages,
            CompletionOptions {
                key: &self.key_for_endpoint(endpoint),
                format: None,
                max_tokens: Some(1024),
            },
            |_| {},
        )
        .await
    }

    pub async fn complete_with_updates<M: Serialize, F: FnMut(StreamUpdate)>(
        &self,
        endpoint: &str,
        model: &str,
        messages: Vec<M>,
        on_update: F,
    ) -> Result<String, AiFailure> {
        self.execute_completion(
            endpoint,
            model,
            messages,
            CompletionOptions {
                key: &self.key_for_endpoint(endpoint),
                format: None,
                max_tokens: None,
            },
            on_update,
        )
        .await
    }

    pub async fn complete_translation_with_updates<F: FnMut(StreamUpdate)>(
        &self,
        endpoint: &str,
        model: &str,
        messages: Vec<Value>,
        evaluation: bool,
        mut on_update: F,
    ) -> Result<String, AiFailure> {
        let (name, value) = if evaluation {
            ("translation_evaluation", evaluation_json_schema())
        } else {
            ("sentence_pair", sentence_pair_json_schema())
        };
        let schema = ResponseFormat::strict_schema(name, value);
        let result = self
            .execute_completion(
                endpoint,
                model,
                messages.clone(),
                CompletionOptions {
                    key: &self.key_for_endpoint(endpoint),
                    format: Some(&schema),
                    max_tokens: Some(256),
                },
                &mut on_update,
            )
            .await;
        match result {
            Err(error) if error.structured_request_rejected() => {
                self.complete_with_updates(endpoint, model, messages, on_update)
                    .await
            }
            other => other,
        }
    }

    pub async fn complete_with_progress<F: FnMut(&str)>(
        &self,
        endpoint: &str,
        model: &str,
        messages: Vec<Value>,
        mut on_delta: F,
    ) -> Result<String, AiFailure> {
        self.complete_with_updates(endpoint, model, messages, |update| {
            if let StreamUpdate::Content(delta) = update {
                on_delta(&delta);
            }
        })
        .await
    }
}
