use crate::{
    AiClientError, StreamUpdate,
    config::chat_url,
    error::{http_failure, request_error},
    stream::SseDecoder,
};
use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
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
    max_completion_tokens: u32,
}

pub struct ToolTurnRequest<'a> {
    pub messages: &'a [ToolMessage],
    pub tools: &'a [ToolDefinition],
    pub tool_choice: ToolChoice,
    pub streaming: bool,
    pub max_completion_tokens: u32,
    pub temperature: f32,
}

impl<'a> ToolTurnRequest<'a> {
    pub fn new(messages: &'a [ToolMessage], tools: &'a [ToolDefinition]) -> Self {
        Self {
            messages,
            tools,
            tool_choice: ToolChoice::default(),
            streaming: true,
            max_completion_tokens: 2048,
            temperature: 0.2,
        }
    }
}

#[derive(Deserialize)]
struct Completion {
    choices: Vec<Choice>,
}

#[derive(Deserialize)]
struct Choice {
    message: Assistant,
    finish_reason: ToolFinishReason,
}

#[derive(Deserialize)]
struct Assistant {
    role: ToolRole,
    content: Option<String>,
    #[serde(default)]
    tool_calls: Option<Vec<ToolCall>>,
}

pub async fn request_turn<F: FnMut(StreamUpdate)>(
    http: &reqwest::Client,
    endpoint: &str,
    model: &str,
    input: ToolTurnRequest<'_>,
    api_key: &str,
    mut on_update: F,
) -> Result<ToolTurn, AiClientError> {
    let messages = input.messages;
    let tools = input.tools;
    let choice = &input.tool_choice;
    let streaming = input.streaming;
    if !(64..=16_384).contains(&input.max_completion_tokens)
        || !input.temperature.is_finite()
        || !(0.0..=2.0).contains(&input.temperature)
    {
        return Err(AiClientError(
            "AI tool output budget or temperature is invalid".into(),
        ));
    }
    validate_conversation(messages)
        .and_then(|()| validate_tools(tools, choice))
        .map_err(|error| AiClientError(error.to_string()))?;
    let url = chat_url(endpoint, api_key)?;
    let body = ToolRequest {
        model,
        messages,
        tools,
        tool_choice: choice,
        stream: streaming,
        temperature: input.temperature,
        max_completion_tokens: input.max_completion_tokens,
    };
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
        return Err(AiClientError(
            "AI tool endpoint redirected; configure its direct URL".into(),
        ));
    }
    let status = response.status();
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
            return Err(AiClientError("AI tool response exceeded size limit".into()));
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
        let completion: Completion = serde_json::from_slice(&bytes).map_err(|_| {
            AiClientError("AI provider returned unsupported or invalid tool-completion JSON".into())
        })?;
        if completion.choices.len() != 1 {
            return Err(AiClientError(
                "AI tool completion requires exactly one choice".into(),
            ));
        }
        let completion = completion
            .choices
            .into_iter()
            .next()
            .ok_or_else(|| AiClientError("AI returned no tool completion".into()))?;
        ToolTurn {
            message: ToolMessage {
                role: completion.message.role,
                content: completion.message.content,
                tool_calls: completion.message.tool_calls.unwrap_or_default(),
                tool_call_id: None,
            },
            finish_reason: completion.finish_reason,
        }
    };
    turn.validate()
        .map_err(|error| AiClientError(error.to_string()))?;
    if turn.finish_reason == ToolFinishReason::Stop
        && matches!(
            choice,
            ToolChoice::Mode(ToolMode::Required) | ToolChoice::Function { .. }
        )
    {
        return Err(AiClientError(
            "AI provider did not honor required tool selection".into(),
        ));
    }
    for call in &turn.message.tool_calls {
        if matches!(choice, ToolChoice::Mode(ToolMode::None))
            || matches!(choice, ToolChoice::Function { function, .. } if function.name != call.function.name)
        {
            return Err(AiClientError(
                "AI provider called a tool prohibited by tool_choice".into(),
            ));
        }
        if !tools
            .iter()
            .any(|tool| tool.function.name == call.function.name)
        {
            return Err(AiClientError("AI called an unregistered tool".into()));
        }
    }
    Ok(turn)
}
