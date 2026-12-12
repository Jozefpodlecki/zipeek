use crate::diagnostics::StreamActivity;
use crate::tools;
use reqwest::Client;
#[cfg(not(target_arch = "wasm32"))]
use reqwest::{Certificate, ClientBuilder, Url, redirect::Policy};
#[cfg(not(target_arch = "wasm32"))]
use std::net::SocketAddr;
#[cfg(not(target_arch = "wasm32"))]
use zipeek_local_tls::{AI_PORT, CertificateDirectory};
#[cfg(not(target_arch = "wasm32"))]
use crate::config::managed_endpoint;
use serde_json::Value;
#[cfg(not(target_arch = "wasm32"))]
use std::time::Duration;
#[cfg(not(target_arch = "wasm32"))]
use zipeek_ai_protocol::failure::HTTP_COMPLETION_DEADLINE;

use futures_util::StreamExt;

use serde::Serialize;
use serde_json::json;

use crate::StreamUpdate;
use crate::config::chat_url;
use crate::diagnostics::{finish_reason, log_usage};
use crate::error::{http_failure, request_error};
use crate::prompts::{
    TranslationDirection, connectivity_messages, translation_messages, validate_source,
};
use crate::protocol::{ChatCompletionRequest, ChatCompletionResponse};
use crate::stream::SseDecoder;
use crate::{
    AiClientError, RealtimeReasoningMode, ResponseFormat, TextCompletionOutcome, ToolTurn,
    ToolTurnOutcome, ToolTurnRequest,
};

#[cfg(not(target_arch = "wasm32"))]
fn managed_tls(builder: ClientBuilder, url: &Url) -> Result<ClientBuilder, AiClientError> {
    if !managed_endpoint(url) {
        return Ok(builder);
    }
    let ca = CertificateDirectory::services()
        .and_then(|directory| directory.client_ca())
        .map_err(|error| AiClientError::Message(format!("Local AI TLS trust: {error}")))?;
    let root = Certificate::from_der(&ca).map_err(request_error)?;
    Ok(builder.tls_certs_only([root])
        .resolve("localhost", SocketAddr::from(([127, 0, 0, 1], AI_PORT)))
        .no_proxy()
        .https_only(true))
}

#[derive(Clone, Copy, Debug)]
pub struct CompletionOptions {
    pub streaming: bool,
    pub max_completion_tokens: Option<u32>,
    pub reasoning: Option<RealtimeReasoningMode>,
}

impl Default for CompletionOptions {
    fn default() -> Self {
        Self {
            streaming: true,
            max_completion_tokens: None,
            reasoning: None,
        }
    }
}

#[derive(Clone, Debug)]
pub struct AiClient(ClientConfig);

#[derive(Clone, Debug)]
struct ClientConfig {
    endpoint: String,
    model: String,
    http: Client,
}

impl AiClient {
    pub async fn complete_tool_turn<F: FnMut(StreamUpdate)>(
        &self,
        request: ToolTurnRequest<'_>,
        api_key: &str,
        on_update: F,
    ) -> Result<ToolTurn, AiClientError> {
        self.complete_tool_turn_outcome(request, api_key, on_update)
            .await?
            .into_turn()
    }

    pub async fn complete_tool_turn_outcome<F: FnMut(StreamUpdate)>(
        &self,
        request: ToolTurnRequest<'_>,
        api_key: &str,
        on_update: F,
    ) -> Result<ToolTurnOutcome, AiClientError> {
        tools::request_turn(
            &self.0.http,
            &self.0.endpoint,
            &self.0.model,
            request,
            api_key,
            on_update,
        )
        .await
    }
    pub fn new(endpoint: &str, model: &str) -> Result<Self, AiClientError> {
        let model = model.trim();
        if model.is_empty() {
            return Err(AiClientError::Message(
                "Configure your AI model in Settings first".to_owned(),
            ));
        }
        let url = chat_url(endpoint, "")?;

        #[cfg(not(target_arch = "wasm32"))]
        let builder = managed_tls(Client::builder()
            .timeout(HTTP_COMPLETION_DEADLINE)
            .redirect(Policy::none()), &url)?;

        #[cfg(target_arch = "wasm32")]
        let builder = {
            let _ = url;
            Client::builder()
        };

        let http = builder.build().map_err(|_| {
            AiClientError::Message("Could not initialize AI HTTP client".to_owned())
        })?;
        Ok(Self(ClientConfig {
            endpoint: endpoint.trim().to_owned(),
            model: model.to_owned(),
            http,
        }))
    }

    pub fn with_model(&self, model: &str) -> Result<Self, AiClientError> {
        let model = model.trim();
        if model.is_empty() {
            return Err(AiClientError::Message("AI model must not be blank".into()));
        }
        let mut client = self.clone();
        client.0.model = model.to_owned();
        Ok(client)
    }

    pub async fn complete_with_updates<F, M>(
        &self,
        messages: Vec<M>,
        api_key: &str,
        on_update: F,
    ) -> Result<String, AiClientError>
    where
        F: FnMut(StreamUpdate),
        M: Serialize,
    {
        self.complete_with_format(messages, api_key, None, on_update)
            .await
    }

    pub async fn complete_with_format<F, M>(
        &self,
        messages: Vec<M>,
        api_key: &str,
        response_format: Option<&ResponseFormat>,
        on_update: F,
    ) -> Result<String, AiClientError>
    where
        F: FnMut(StreamUpdate),
        M: Serialize,
    {
        self.complete_with_budget(messages, api_key, response_format, None, on_update)
            .await
    }

    pub async fn complete_with_budget<F, M>(
        &self,
        messages: Vec<M>,
        api_key: &str,
        response_format: Option<&ResponseFormat>,
        max_completion_tokens: Option<u32>,
        on_update: F,
    ) -> Result<String, AiClientError>
    where
        F: FnMut(StreamUpdate),
        M: Serialize,
    {
        self.complete_with_options(
            messages,
            api_key,
            response_format,
            CompletionOptions {
                max_completion_tokens,
                ..CompletionOptions::default()
            },
            on_update,
        )
        .await
    }

    pub async fn complete_with_options<F, M>(
        &self,
        messages: Vec<M>,
        api_key: &str,
        response_format: Option<&ResponseFormat>,
        options: CompletionOptions,
        on_update: F,
    ) -> Result<String, AiClientError>
    where
        F: FnMut(StreamUpdate),
        M: Serialize,
    {
        self.complete_text_outcome(messages, api_key, response_format, options, on_update)
            .await?
            .into_text()
    }

    pub async fn complete_text_outcome<F, M>(
        &self,
        messages: Vec<M>,
        api_key: &str,
        response_format: Option<&ResponseFormat>,
        options: CompletionOptions,
        mut on_update: F,
    ) -> Result<TextCompletionOutcome, AiClientError>
    where
        F: FnMut(StreamUpdate),
        M: Serialize,
    {
        let mut activity = StreamActivity::default();
        let mut on_update = |update| {
            activity.observe(&update);
            on_update(update);
        };
        let max_completion_tokens = options.max_completion_tokens;
        if max_completion_tokens == Some(0) {
            return Err(AiClientError::Message(
                "AI output token budget must be positive when configured".to_owned(),
            ));
        }
        if messages.is_empty() {
            return Err(AiClientError::Message(
                "AI request requires messages".to_owned(),
            ));
        }
        let endpoint = chat_url(&self.0.endpoint, api_key)?;
        let body = ChatCompletionRequest {
            model: &self.0.model,
            messages: &messages,
            temperature: 0.2,
            stream: options.streaming,
            reasoning: options.reasoning,
            max_completion_tokens,
            response_format,
        };
        let request_bytes = serde_json::to_vec(&body)
            .map_err(|_| AiClientError::Message("Cannot encode AI completion request".into()))?
            .len();
        tracing::info!(
            model = %self.0.model,
            message_count = messages.len(), request_bytes,
            output_tokens = ?max_completion_tokens, streaming = options.streaming,
            reasoning = ?options.reasoning, structured = response_format.is_some(),
            "Sending text completion"
        );
        let mut request = self
            .0
            .http
            .post(endpoint.clone())
            .header(
                reqwest::header::ACCEPT,
                if options.streaming {
                    "text/event-stream"
                } else {
                    "application/json"
                },
            )
            .json(&body);
        if !api_key.is_empty() {
            request = request.bearer_auth(api_key);
        }
        let response = request.send().await.map_err(request_error)?;
        if response.url() != &endpoint {
            return Err(AiClientError::Message(
                "AI endpoint redirected to a different URL; use the final /v1/ base URL directly"
                    .to_owned(),
            ));
        }
        let status = response.status();
        tracing::info!(
            http_status = status.as_u16(),
            "Text completion HTTP response"
        );
        if !status.is_success() {
            let body = response.text().await.map_err(request_error)?;
            return Err(http_failure(status, &body, api_key));
        }

        let is_event_stream = response
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .is_some_and(|value| value.to_ascii_lowercase().starts_with("text/event-stream"));
        if !is_event_stream {
            let body = response.bytes().await.map_err(request_error)?;
            if body.len() > 4 * 1024 * 1024 {
                return Err(AiClientError::Message(
                    "AI response exceeded the maximum supported size".to_owned(),
                ));
            }
            let payload: ChatCompletionResponse =
                serde_json::from_slice(&body).map_err(AiClientError::Json)?;
            log_usage(payload.usage.as_ref());
            let choice = payload.choices.into_iter().next().ok_or_else(|| {
                AiClientError::Message("AI returned no completion choices".to_owned())
            })?;
            let reasoning_chars = choice
                .message
                .reasoning_content
                .as_ref()
                .or(choice.message.reasoning.as_ref())
                .map_or(0, |value| value.chars().count());
            tracing::info!(
                finish_reason = finish_reason(choice.finish_reason.as_deref()),
                content_bytes = choice.message.content.as_ref().map_or(0, String::len),
                reasoning_chars,
                tool_calls = choice.message.tool_calls.as_ref().map_or(0, Vec::len),
                "Buffered text completion finished"
            );
            if reasoning_chars > 0 {
                on_update(StreamUpdate::Reasoning {
                    received_chars: reasoning_chars,
                });
            }
            if choice.finish_reason.as_deref() == Some("length") {
                return Err(AiClientError::OutputLimit);
            }
            if choice.finish_reason.as_deref() == Some("tool_calls")
                || choice
                    .message
                    .tool_calls
                    .as_ref()
                    .is_some_and(|calls| !calls.is_empty())
            {
                return Err(AiClientError::Message("AI returned tool calls to a text-only request; use the tool-capable client API".into()));
            }
            let content = choice
                .message
                .content
                .filter(|content| !content.trim().is_empty());
            let Some(content) = content else {
                if choice.finish_reason.as_deref() == Some("stop") {
                    return Ok(TextCompletionOutcome::EmptyStop { reasoning_chars });
                }
                return Err(AiClientError::Message(format!(
                    "AI returned no text response (finish_reason={}, reasoning_chars={reasoning_chars})",
                    finish_reason(choice.finish_reason.as_deref())
                )));
            };
            on_update(StreamUpdate::Content(content.clone()));
            return Ok(TextCompletionOutcome::Completed(content.trim().to_owned()));
        }

        let mut decoder = SseDecoder::default();
        let mut stream = response.bytes_stream();
        while let Some(chunk) = stream.next().await {
            let chunk = chunk.map_err(request_error)?;
            decoder.push(&chunk, &mut on_update)?;
            if decoder.is_done() {
                break;
            }
        }
        decoder.finish_text_outcome(&mut on_update)
    }

    pub async fn complete_streaming<F, M>(
        &self,
        messages: Vec<M>,
        api_key: &str,
        mut on_delta: F,
    ) -> Result<String, AiClientError>
    where
        F: FnMut(&str),
        M: Serialize,
    {
        self.complete_with_updates(messages, api_key, |update| {
            if let StreamUpdate::Content(content) = update {
                on_delta(&content);
            }
        })
        .await
    }

    pub async fn complete<M: Serialize>(
        &self,
        messages: Vec<M>,
        api_key: &str,
    ) -> Result<String, AiClientError> {
        self.complete_streaming(messages, api_key, |_| {}).await
    }

    pub async fn translate(
        &self,
        source: &str,
        direction: TranslationDirection,
        api_key: &str,
    ) -> Result<String, AiClientError> {
        let source = validate_source(source)?;
        self.complete(translation_messages(source, direction), api_key)
            .await
    }

    pub async fn test_connection(&self, api_key: &str) -> Result<String, AiClientError> {
        let reply = self.complete(connectivity_messages(), api_key).await?;
        Ok(format!(
            "Connection succeeded. Model responded ({} characters).",
            reply.chars().count()
        ))
    }

    pub async fn connection_details(&self, api_key: &str) -> Result<String, AiClientError> {
        let messages = connectivity_messages();
        let reply = self.complete(messages.clone(), api_key).await?;
        let clipped: String = reply.chars().take(600).collect();
        Ok(json!({
            "model": self.0.model,
            "messages": messages,
            "reply": clipped,
            "truncated": reply.chars().count() > 600,
        })
        .to_string())
    }
}

pub async fn discover_models(endpoint: &str, api_key: &str) -> Result<Vec<String>, AiClientError> {
    let mut url = chat_url(endpoint, api_key)?;
    let prefix = url
        .path()
        .strip_suffix("chat/completions")
        .ok_or_else(|| AiClientError::Message("Invalid AI API base URL".into()))?
        .to_owned();
    url.set_path(&format!("{prefix}models"));
    #[cfg(not(target_arch = "wasm32"))]
    let builder = managed_tls(Client::builder()
        .timeout(Duration::from_secs(15))
        .redirect(Policy::none()), &url)?;
    #[cfg(target_arch = "wasm32")]
    let builder = Client::builder();
    let client = builder.build().map_err(request_error)?;
    let mut request = client.get(url.clone());
    if !api_key.is_empty() {
        request = request.bearer_auth(api_key);
    }
    let response = request.send().await.map_err(request_error)?;
    if response.url() != &url {
        return Err(AiClientError::Message(
            "Model discovery redirected to a different URL".into(),
        ));
    }
    if !response.status().is_success() {
        let status = response.status();
        return Err(AiClientError::Message(format!(
            "Model discovery failed: HTTP {status}"
        )));
    }
    let bytes = response.bytes().await.map_err(request_error)?;
    if bytes.len() > 1024 * 1024 {
        return Err(AiClientError::Message(
            "Model inventory is too large".into(),
        ));
    }
    let payload: Value = serde_json::from_slice(&bytes)
        .map_err(|_| AiClientError::Message("Invalid model inventory JSON".into()))?;
    models_from_payload(&payload)
}

fn models_from_payload(payload: &Value) -> Result<Vec<String>, AiClientError> {
    let list = payload
        .get("data")
        .and_then(Value::as_array)
        .ok_or_else(|| AiClientError::Message("Model inventory lacks a data array".into()))?;
    let models: Vec<String> = list
        .iter()
        .take(100)
        .filter_map(|item| item.get("id").and_then(Value::as_str))
        .filter(|id| !id.trim().is_empty() && id.len() <= 256)
        .map(str::to_owned)
        .collect();
    if models.is_empty() {
        return Err(AiClientError::Message(
            "No models available at this endpoint".into(),
        ));
    }
    Ok(models)
}

#[cfg(test)]
mod model_discovery_tests {
    use super::models_from_payload;
    use serde_json::json;

    #[test]
    fn rejects_invalid_inventories_and_filters_bad_ids() {
        assert!(models_from_payload(&json!({})).is_err());
        assert!(models_from_payload(&json!({"data": []})).is_err());
        let models = models_from_payload(&json!({
            "data": [{"id": "qwen-instruct"}, {"id": ""}, {"wrong": "value"}]
        }))
        .expect("valid inventory");
        assert_eq!(models, vec!["qwen-instruct"]);
    }
}
