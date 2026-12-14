use crate::diagnostics;
use crate::diagnostics::StreamActivity;
use crate::diagnostics::{Usage, log_usage};
use crate::{
    AiClientError, ResponseFormat, StreamUpdate,
    config::chat_url,
    error::{http_failure, request_error},
    stream::SseDecoder,
};
use futures_util::StreamExt;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use zipeek_ai_protocol::realtime::RealtimeReasoningMode;
use zipeek_ai_protocol::tool_calling::{
    ToolCall, ToolChoice, ToolDefinition, ToolFinishReason, ToolMessage, ToolMode, ToolRole,
    ToolTurn, validate_conversation, validate_tools,
};

#[derive(Serialize)]
struct ToolRequest<'a> {
    model: &'a str,
    messages: &'a [ToolMessage],
    tools: &'a [ToolDefinition],
    tool_choice: &'a ToolChoice,
    stream: bool,
    temperature: f32,
    #[serde(skip_serializing_if = "Option::is_none")]
    max_completion_tokens: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reasoning: Option<RealtimeReasoningMode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    response_format: Option<&'a ResponseFormat>,
}

#[derive(Debug)]
pub enum ToolTurnOutcome {
    Completed(ToolTurn),
    EmptyStop,
}

impl ToolTurnOutcome {
    pub fn into_turn(self) -> Result<ToolTurn, AiClientError> {
        match self {
            Self::Completed(turn) => Ok(turn),
            Self::EmptyStop => Err(AiClientError::empty_tool_completion()),
        }
    }
}

pub struct ToolTurnRequest<'a> {
    pub response_format: Option<&'a ResponseFormat>,
    pub messages: &'a [ToolMessage],
    pub tools: &'a [ToolDefinition],
    pub tool_choice: ToolChoice,
    pub streaming: bool,
    pub max_completion_tokens: Option<u32>,
    pub temperature: f32,
    pub reasoning: Option<RealtimeReasoningMode>,
}

impl<'a> ToolTurnRequest<'a> {
    pub fn new(messages: &'a [ToolMessage], tools: &'a [ToolDefinition]) -> Self {
        Self {
            response_format: None,
            messages,
            tools,
            tool_choice: ToolChoice::default(),
            streaming: true,
            max_completion_tokens: Some(2048),
            temperature: 0.2,
            reasoning: None,
        }
    }
}

#[derive(Deserialize)]
struct Completion {
    choices: Vec<Choice>,
    usage: Option<Usage>,
}

#[derive(Deserialize)]
struct Choice {
    message: Assistant,
    finish_reason: String,
}

#[derive(Deserialize)]
struct Assistant {
    role: ToolRole,
    content: Option<String>,
    reasoning_content: Option<String>,
    reasoning: Option<String>,
    #[serde(default)]
    tool_calls: Option<Vec<ToolCall>>,
}

pub async fn request_turn<F: FnMut(StreamUpdate)>(
    http: &Client,
    endpoint: &str,
    model: &str,
    input: ToolTurnRequest<'_>,
    api_key: &str,
    mut on_update: F,
) -> Result<ToolTurnOutcome, AiClientError> {
    let mut activity = StreamActivity::default();
    let mut on_update = |update| {
        activity.observe(&update);
        on_update(update);
    };
    let messages = input.messages;
    let tools = input.tools;
    let choice = &input.tool_choice;
    let streaming = input.streaming;
    if input.max_completion_tokens.is_some_and(|limit| limit == 0)
        || !input.temperature.is_finite()
        || !(0.0..=2.0).contains(&input.temperature)
    {
        return Err(AiClientError::Message(
            "AI tool output budget or temperature is invalid".into(),
        ));
    }
    validate_conversation(messages)
        .and_then(|()| validate_tools(tools, choice))
        .map_err(AiClientError::Contract)?;
    let url = chat_url(endpoint, api_key)?;
    let body = ToolRequest {
        response_format: input.response_format,
        model,
        messages,
        tools,
        tool_choice: choice,
        stream: streaming,
        temperature: input.temperature,
        max_completion_tokens: input.max_completion_tokens,
        reasoning: input.reasoning,
    };
    let request_bytes = serde_json::to_vec(&body)
        .map_err(|_| AiClientError::Message("Cannot encode AI tool request".into()))?
        .len();
    tracing::info!(model, message_count = messages.len(), tool_count = tools.len(),
        request_bytes, output_tokens = ?input.max_completion_tokens, streaming,
        reasoning = ?input.reasoning, "Sending tool completion");
    let mut request = http
        .post(url.clone())
        .header(
            reqwest::header::ACCEPT,
            if streaming {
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
    if response.url() != &url {
        return Err(AiClientError::Message(
            "AI tool endpoint redirected; configure its direct URL".into(),
        ));
    }
    let status = response.status();
    tracing::info!(
        http_status = status.as_u16(),
        "Tool completion HTTP response"
    );
    let sse = response
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value.to_ascii_lowercase().starts_with("text/event-stream"));
    let mut decoder = SseDecoder::for_tools();
    let mut bytes = Vec::new();
    let mut received = 0_usize;
    let mut stream = response.bytes_stream();
    while let Some(chunk) = stream.next().await {
        let chunk = chunk.map_err(request_error)?;
        received = received.saturating_add(chunk.len());
        if received > 4 * 1024 * 1024 {
            return Err(AiClientError::Message(
                "AI tool response exceeded size limit".into(),
            ));
        }
        if status.is_success() && sse {
            decoder.push(&chunk, &mut on_update)?;
            if decoder.is_done() {
                break;
            }
        } else {
            bytes.extend_from_slice(&chunk);
        }
    }
    tracing::debug!(
        response_bytes = received,
        streaming = sse,
        "Tool response received"
    );
    if !status.is_success() {
        return Err(http_failure(
            status,
            &String::from_utf8_lossy(&bytes),
            api_key,
        ));
    }
    let turn = if sse {
        decoder.finish_turn(&mut on_update)?
    } else {
        let completion: Completion = serde_json::from_slice(&bytes).map_err(AiClientError::Json)?;
        log_usage(completion.usage.as_ref());
        if completion.choices.len() != 1 {
            return Err(AiClientError::Message(
                "AI tool completion requires exactly one choice".into(),
            ));
        }
        let completion = completion
            .choices
            .into_iter()
            .next()
            .ok_or_else(|| AiClientError::Message("AI returned no tool completion".into()))?;
        let reasoning_chars = completion
            .message
            .reasoning_content
            .as_ref()
            .or(completion.message.reasoning.as_ref())
            .map_or(0, |value| value.chars().count());
        let reason = diagnostics::finish_reason(Some(completion.finish_reason.as_str()));
        tracing::info!(
            finish_reason = reason,
            content_bytes = completion.message.content.as_ref().map_or(0, String::len),
            tool_calls = completion.message.tool_calls.as_ref().map_or(0, Vec::len),
            reasoning_chars,
            "Buffered tool completion finished"
        );
        if reasoning_chars > 0 {
            on_update(StreamUpdate::Reasoning {
                received_chars: reasoning_chars,
            });
        }
        let finish_reason = match completion.finish_reason.as_str() {
            "stop" => ToolFinishReason::Stop,
            "tool_calls" => ToolFinishReason::ToolCalls,
            "length" => return Err(AiClientError::OutputLimit),
            _ => {
                return Err(AiClientError::Message(format!(
                    "AI tool completion has unsupported finish_reason={reason}"
                )));
            }
        };
        ToolTurn {
            message: ToolMessage {
                role: completion.message.role,
                content: completion.message.content,
                tool_calls: completion.message.tool_calls.unwrap_or_default(),
                tool_call_id: None,
            },
            finish_reason,
        }
    };
    if turn.message.role == ToolRole::Assistant
        && turn.message.tool_call_id.is_none()
        && turn.finish_reason == ToolFinishReason::Stop
        && turn.message.tool_calls.is_empty()
        && turn
            .message
            .content
            .as_deref()
            .is_none_or(|text| text.trim().is_empty())
    {
        tracing::warn!("Provider stopped without assistant text or tool calls");
        return Ok(ToolTurnOutcome::EmptyStop);
    }
    turn.validate().map_err(AiClientError::Contract)?;
    if turn.finish_reason == ToolFinishReason::Stop
        && matches!(
            choice,
            ToolChoice::Mode(ToolMode::Required) | ToolChoice::Function { .. }
        )
    {
        return Err(AiClientError::Message(
            "AI provider did not honor required tool selection".into(),
        ));
    }
    for call in &turn.message.tool_calls {
        if matches!(choice, ToolChoice::Mode(ToolMode::None))
            || matches!(choice, ToolChoice::Function { function, .. } if function.name != call.function.name)
        {
            return Err(AiClientError::Message(
                "AI provider called a tool prohibited by tool_choice".into(),
            ));
        }
        if !tools
            .iter()
            .any(|tool| tool.function.name == call.function.name)
        {
            return Err(AiClientError::Message(
                "AI called an unregistered tool".into(),
            ));
        }
    }
    Ok(ToolTurnOutcome::Completed(turn))
}

#[cfg(test)]
mod budget_tests {
    use super::ToolRequest;
    use zipeek_ai_protocol::tool_calling::ToolChoice;

    #[test]
    fn omitted_budget_is_not_sent_to_provider() {
        let choice = ToolChoice::default();
        let mut request = ToolRequest {
            response_format: None,
            model: "fixture",
            messages: &[],
            tools: &[],
            tool_choice: &choice,
            stream: true,
            temperature: 0.2,
            max_completion_tokens: None,
            reasoning: None,
        };
        let omitted = serde_json::to_value(&request).unwrap();
        assert!(omitted.get("max_completion_tokens").is_none());
        request.max_completion_tokens = Some(24_000);
        let configured = serde_json::to_value(&request).unwrap();
        assert_eq!(configured["max_completion_tokens"], 24_000);
    }
}
