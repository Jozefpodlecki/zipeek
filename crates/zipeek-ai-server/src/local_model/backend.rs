use super::ModelPath;
use crate::tool_output::ToolOutput;
use mistralrs::ToolChoice as MistralrsToolChoice;
use serde_json::Value;
use std::mem;
use std::{
    sync::Arc,
    time::{Duration, Instant},
};
use tokio::runtime::Handle;
use zipeek_ai_core::ToolCall;

use mistralrs::{
    CalledFunction, Constraint, DeviceLayerMapMetadata, DeviceMapMetadata, GgufModelBuilder, Model,
    RequestBuilder, Response, TextMessageRole, TokenSource, Tool, ToolCallResponse, ToolCallType,
};
use zipeek_ai_core::{
    ChatRole, GenerationBackend, GenerationCancellation, GenerationError, GenerationEvent,
    GenerationFuture, GenerationRequest, ReasoningMode, ToolChoice, ToolSupport,
};

use super::{
    config::LocalModelConfig, reasoning::ReasoningSplitter, structured_output::StructuredOutput,
};
use crate::contract_schema::schema_for;

#[derive(Clone)]
pub struct LocalModel(Arc<Model>);

impl LocalModel {
    pub async fn load(config: LocalModelConfig) -> Result<Self, String> {
        let started = Instant::now();
        tracing::info!(
            gpu_layers = config.gpu_layers,
            context_tokens = config.context_tokens,
            max_sequences = 1,
            force_cpu = config.gpu_layers == 0,
            event = "local_model_loading"
        );
        let path = ModelPath::new(config.path)
            .map_err(|error| error.to_string())?
            .into_path();
        let directory = path
            .parent()
            .and_then(|path| path.to_str())
            .ok_or("Model directory must be valid UTF-8")?
            .to_owned();
        let filename = path
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or("Model filename must be valid UTF-8")?
            .to_owned();
        let model = tokio::task::spawn_blocking(move || {
            let mut builder = GgufModelBuilder::new(directory, vec![filename])
                .with_token_source(TokenSource::None)
                .with_max_model_len(config.context_tokens as usize)
                .with_max_num_seqs(1);
            if config.gpu_layers == 0 {
                builder = builder.with_force_cpu();
            } else {
                builder =
                    builder.with_device_mapping(DeviceMapMetadata::from_num_device_layers(vec![
                        DeviceLayerMapMetadata {
                            ordinal: 0,
                            layers: config.gpu_layers as usize,
                        },
                    ]));
            }
            Handle::current()
                .block_on(builder.build())
                .map(|model| Self(Arc::new(model)))
                .map_err(|error| error.to_string())
        })
        .await
        .map_err(|error| error.to_string())?;
        tracing::info!(
            elapsed_ms = started.elapsed().as_millis() as u64,
            success = model.is_ok(),
            event = "local_model_loaded"
        );
        model
    }
}

fn build_request(request: GenerationRequest) -> Result<RequestBuilder, GenerationError> {
    request.validate()?;
    let mut builder = RequestBuilder::new().with_truncate_sequence(false);
    let tools = request.tools.iter().map(|tool| {
        let parameters: Value = serde_json::from_str(&tool.parameters).map_err(|_| GenerationError::InvalidRequest("tool schema is not JSON"))?;
        serde_json::from_value::<Tool>(serde_json::json!({"type":"function", "function":{"name":tool.name,"description":tool.description,"parameters":parameters,"strict":tool.strict}})).map_err(|error| GenerationError::Backend(error.to_string()))
    }).collect::<Result<Vec<_>, _>>()?;
    let choice = match &request.tool_choice {
        ToolChoice::Auto => MistralrsToolChoice::Auto,
        ToolChoice::None => MistralrsToolChoice::None,
        ToolChoice::Required => MistralrsToolChoice::Required,
        ToolChoice::Function(name) => MistralrsToolChoice::Tool(
            tools
                .iter()
                .find(|tool| &tool.function.name == name)
                .cloned()
                .ok_or(GenerationError::InvalidRequest(
                    "selected tool is not registered",
                ))?,
        ),
    };
    if !tools.is_empty() {
        builder = builder.set_tools(tools).set_tool_choice(choice);
    }
    for message in request.messages {
        if message.role == ChatRole::Tool {
            builder = builder.add_tool_message(
                message.content,
                message
                    .tool_call_id
                    .ok_or(GenerationError::InvalidRequest("missing tool call ID"))?,
            );
            continue;
        }
        let role = match message.role {
            ChatRole::System => TextMessageRole::System,
            ChatRole::User => TextMessageRole::User,
            ChatRole::Assistant => TextMessageRole::Assistant,
            ChatRole::Tool => return Err(GenerationError::InvalidRequest("invalid tool role")),
        };
        if message.tool_calls.is_empty() {
            builder = builder.add_message(role, message.content);
        } else {
            let calls = message
                .tool_calls
                .into_iter()
                .enumerate()
                .map(|(index, call)| ToolCallResponse {
                    index,
                    id: call.id,
                    tp: ToolCallType::Function,
                    function: CalledFunction {
                        name: call.name,
                        arguments: call.arguments,
                    },
                })
                .collect();
            builder = builder.add_message_with_tool_call(role, message.content, calls);
        }
    }
    builder = if request.options.temperature == 0.0 {
        builder.set_deterministic_sampler()
    } else {
        builder.set_sampler_temperature(request.options.temperature as f64)
    }
    .set_sampler_max_len(request.options.max_output_tokens as usize);
    builder = match request.options.reasoning {
        ReasoningMode::Auto => builder,
        ReasoningMode::Disabled => builder.enable_thinking(false),
        ReasoningMode::Enabled => builder.enable_thinking(true),
    };
    if let Some(schema) = schema_for(&request.format) {
        builder = builder.set_constraint(Constraint::JsonSchema(schema));
    } else if matches!(
        request.format,
        zipeek_ai_core::GenerationFormat::JsonSchema { .. }
    ) {
        return Err(GenerationError::InvalidRequest(
            "invalid custom JSON schema",
        ));
    }
    Ok(builder)
}

async fn cancelled(cancellation: &GenerationCancellation) {
    loop {
        if cancellation.is_cancelled() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
}

struct Output {
    splitter: ReasoningSplitter,
    structured: StructuredOutput,
    bytes: usize,
    tools: ToolOutput,
}

impl Output {
    fn emit(
        &mut self,
        event: GenerationEvent,
        on_event: &mut (dyn FnMut(GenerationEvent) + Send),
    ) -> Result<(), GenerationError> {
        let text = match &event {
            GenerationEvent::Content(text) | GenerationEvent::Reasoning(text) => text,
            GenerationEvent::ToolCalls(_) | GenerationEvent::Complete => {
                return Err(GenerationError::InvalidResponse(
                    "Unexpected completion marker".into(),
                ));
            }
        };
        self.bytes = self.bytes.checked_add(text.len()).ok_or_else(|| {
            GenerationError::OutputLimit("Model output exceeds response limit".into())
        })?;
        if self.bytes > 4 * 1024 * 1024 {
            return Err(GenerationError::OutputLimit(
                "Model output exceeds response limit".into(),
            ));
        }
        if let GenerationEvent::Content(text) = &event {
            self.structured.append(text);
        }
        on_event(event);
        Ok(())
    }

    fn finish(
        mut self,
        reason: &str,
        on_event: &mut (dyn FnMut(GenerationEvent) + Send),
    ) -> Result<(), GenerationError> {
        if reason == "length" {
            return Err(GenerationError::OutputLimit(
                "Model reached its token budget".into(),
            ));
        }
        if reason != self.tools.finish_reason() {
            return Err(GenerationError::InvalidResponse(
                "Unexpected model completion reason".into(),
            ));
        }
        for event in mem::take(&mut self.splitter)
            .finish()
            .map_err(|message| GenerationError::InvalidResponse(message.into()))?
        {
            self.emit(event, on_event)?;
        }
        if let Some(error) = self.tools.finish_error() {
            return Err(GenerationError::UnsupportedCapability(error.into()));
        }
        self.structured.validate()?;
        on_event(GenerationEvent::Complete);
        Ok(())
    }
}

impl GenerationBackend for LocalModel {
    fn tool_support(&self) -> ToolSupport {
        ToolSupport::Unverified
    }

    fn generate<'a>(
        &'a self,
        request: GenerationRequest,
        cancellation: GenerationCancellation,
        on_event: &'a mut (dyn FnMut(GenerationEvent) + Send),
    ) -> GenerationFuture<'a> {
        Box::pin(async move {
            let started = Instant::now();
            let mut first_output = true;
            let mut output = Output {
                splitter: ReasoningSplitter::default(),
                structured: StructuredOutput::new(request.format.clone()),
                bytes: 0,
                tools: ToolOutput::new(&request),
            };
            let request = build_request(request)?;
            let mut stream = tokio::select! {
                biased;
                _ = cancelled(&cancellation) => return Err(GenerationError::Cancelled),
                result = self.0.stream_chat_request(request) => result.map_err(|error| GenerationError::Backend(error.to_string()))?,
            };
            loop {
                let response = tokio::select! {
                    biased;
                    _ = cancelled(&cancellation) => return Err(GenerationError::Cancelled),
                    response = stream.next() => response,
                };
                match response {
                    Some(Response::Chunk(chunk)) => {
                        if let Some(usage) = &chunk.usage {
                            tracing::info!(prompt_tokens = usage.prompt_tokens, generated_tokens = usage.completion_tokens,
                                reasoning_tokens = ?usage.completion_tokens_details.as_ref().map(|details| details.reasoning_tokens),
                                prompt_seconds = usage.total_prompt_time_sec, generation_seconds = usage.total_completion_time_sec,
                                prompt_tokens_per_second = usage.avg_prompt_tok_per_sec, generation_tokens_per_second = usage.avg_compl_tok_per_sec,
                                cached_prompt_tokens = ?usage.prompt_tokens_details.as_ref().map(|details| details.cached_tokens),
                                event = "local_inference_usage");
                        }
                        for choice in chunk.choices {
                            if first_output
                                && (choice
                                    .delta
                                    .content
                                    .as_ref()
                                    .is_some_and(|text| !text.is_empty())
                                    || choice
                                        .delta
                                        .reasoning_content
                                        .as_ref()
                                        .is_some_and(|text| !text.is_empty())
                                    || choice
                                        .delta
                                        .tool_calls
                                        .as_ref()
                                        .is_some_and(|calls| !calls.is_empty()))
                            {
                                first_output = false;
                                tracing::info!(
                                    elapsed_ms = started.elapsed().as_millis() as u64,
                                    event = "local_inference_first_output"
                                );
                            }
                            if choice.index != 0 {
                                return Err(GenerationError::InvalidResponse(
                                    "Unexpected model response choice".into(),
                                ));
                            }
                            if let Some(reasoning) = choice.delta.reasoning_content {
                                output.emit(GenerationEvent::Reasoning(reasoning), on_event)?;
                            }
                            if let Some(content) = choice.delta.content {
                                for event in output.splitter.push(&content) {
                                    output.emit(event, on_event)?;
                                }
                            }
                            if let Some(calls) =
                                choice.delta.tool_calls.filter(|calls| !calls.is_empty())
                            {
                                if calls
                                    .iter()
                                    .enumerate()
                                    .any(|(index, call)| call.index != index)
                                {
                                    return Err(GenerationError::InvalidResponse(
                                        "Noncontiguous native tool-call indices".into(),
                                    ));
                                }
                                let calls = calls
                                    .into_iter()
                                    .map(|call| ToolCall {
                                        id: call.id,
                                        name: call.function.name,
                                        arguments: call.function.arguments,
                                    })
                                    .collect::<Vec<_>>();
                                output
                                    .tools
                                    .accept(calls.clone())
                                    .map_err(|error| GenerationError::Backend(error.into()))?;
                                output.bytes = output.bytes.saturating_add(
                                    serde_json::to_vec(&output.tools.calls)
                                        .map_err(|error| {
                                            GenerationError::Backend(error.to_string())
                                        })?
                                        .len(),
                                );
                                if output.bytes > 4 * 1024 * 1024 {
                                    return Err(GenerationError::OutputLimit(
                                        "Model output exceeds response limit".into(),
                                    ));
                                }
                                on_event(GenerationEvent::ToolCalls(calls));
                            }
                            if cancellation.is_cancelled() {
                                return Err(GenerationError::Cancelled);
                            }
                            if let Some(reason) = choice.finish_reason {
                                return output.finish(&reason, on_event);
                            }
                        }
                    }
                    Some(Response::ValidationError(error)) => {
                        return Err(GenerationError::Backend(format!(
                            "Model rejected request: {error}"
                        )));
                    }
                    Some(Response::InternalError(error)) => {
                        return Err(GenerationError::Backend(error.to_string()));
                    }
                    Some(Response::ModelError(error, _)) => {
                        return Err(GenerationError::Backend(error));
                    }
                    None => {
                        return Err(GenerationError::InvalidResponse(
                            "Model stream ended without a completion marker".into(),
                        ));
                    }
                    _ => {
                        return Err(GenerationError::InvalidResponse(
                            "Unexpected model response type".into(),
                        ));
                    }
                }
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::tool_output::ToolOutput;

    use super::*;
    use mistralrs::{RequestLike, RequestMessage};
    use zipeek_ai_core::{ChatMessage, GenerationFormat, GenerationOptions};

    fn request() -> GenerationRequest {
        GenerationRequest {
            model: "local-gguf".into(),
            messages: vec![ChatMessage {
                role: ChatRole::User,
                content: "你好".into(),
                tool_calls: vec![],
                tool_call_id: None,
            }],
            options: GenerationOptions::default(),
            format: GenerationFormat::Text,
            tools: vec![],
            tool_choice: ToolChoice::Auto,
        }
    }

    fn tool_request() -> GenerationRequest {
        let mut request = request();
        request.messages[0].content = "Call lookup_marker with key marker. After receiving the result, reply with its exact marker only.".into();
        request.tools = vec![zipeek_ai_core::ToolDefinition {name:"lookup_marker".into(), description:"Return the test marker for the supplied key".into(), parameters:r#"{"type":"object","properties":{"key":{"type":"string","enum":["marker"]}},"required":["key"],"additionalProperties":false}"#.into(), strict:Some(true)}];
        request.tool_choice = ToolChoice::Function("lookup_marker".into());
        request.options.reasoning = ReasoningMode::Disabled;
        request.options.temperature = 0.0;
        request.options.max_output_tokens = 256;
        request
    }

    #[test]
    fn native_builder_preserves_tool_selection_and_correlated_messages() {
        let mut request = tool_request();
        request.messages.extend([
            ChatMessage {
                role: ChatRole::Assistant,
                content: String::new(),
                tool_calls: vec![zipeek_ai_core::ToolCall {
                    id: "lookup_1".into(),
                    name: "lookup_marker".into(),
                    arguments: r#"{"key":"marker"}"#.into(),
                }],
                tool_call_id: None,
            },
            ChatMessage {
                role: ChatRole::Tool,
                content: r#"{"marker":"R7K-4821"}"#.into(),
                tool_calls: vec![],
                tool_call_id: Some("lookup_1".into()),
            },
        ]);
        let mut builder = build_request(request).unwrap();
        let (tools, choice) = builder.take_tools().unwrap();
        assert_eq!(tools[0].function.name, "lookup_marker");
        assert!(
            matches!(choice, mistralrs::ToolChoice::Tool(tool) if tool.function.name == "lookup_marker")
        );
        let RequestMessage::Chat { messages, .. } = builder.take_messages() else {
            panic!("Expected chat messages")
        };
        assert_eq!(
            messages[1]["tool_calls"].as_ref().right().unwrap()[0]["id"],
            "lookup_1"
        );
        assert_eq!(
            messages[2]["tool_call_id"]
                .as_ref()
                .left()
                .map(String::as_str),
            Some("lookup_1")
        );
        assert_eq!(
            messages[2]["content"].as_ref().left().map(String::as_str),
            Some(r#"{"marker":"R7K-4821"}"#)
        );
    }

    #[tokio::test]
    #[ignore = "requires ZIPEEK_AI_MODEL_PATH and native inference; loads a real GGUF"]
    async fn native_tools_round_trip_with_real_gguf() {
        let model = LocalModel::load(LocalModelConfig::from_environment().unwrap())
            .await
            .unwrap();
        let mut request = tool_request();
        let mut events = Vec::new();
        model
            .generate(
                request.clone(),
                GenerationCancellation::default(),
                &mut |event| events.push(event),
            )
            .await
            .unwrap();
        assert_eq!(events.last(), Some(&GenerationEvent::Complete));
        let calls = events
            .into_iter()
            .filter_map(|event| match event {
                GenerationEvent::ToolCalls(calls) => Some(calls),
                _ => None,
            })
            .flatten()
            .collect::<Vec<_>>();
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].name, "lookup_marker");
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&calls[0].arguments).unwrap(),
            serde_json::json!({"key":"marker"})
        );
        request.messages.push(ChatMessage {
            role: ChatRole::Assistant,
            content: String::new(),
            tool_calls: calls.clone(),
            tool_call_id: None,
        });
        request.messages.push(ChatMessage {
            role: ChatRole::Tool,
            content: r#"{"marker":"R7K-4821"}"#.into(),
            tool_calls: vec![],
            tool_call_id: Some(calls[0].id.clone()),
        });
        request.tools.clear();
        request.tool_choice = ToolChoice::None;
        let mut answer = String::new();
        model
            .generate(request, GenerationCancellation::default(), &mut |event| {
                if let GenerationEvent::Content(text) = event {
                    answer.push_str(&text);
                }
            })
            .await
            .unwrap();
        assert!(
            answer.contains("R7K-4821"),
            "Tool result was not used: {answer}"
        );
    }

    #[test]
    fn maps_reasoning_modes_without_silently_changing_auto() {
        for (mode, expected) in [
            (ReasoningMode::Auto, None),
            (ReasoningMode::Disabled, Some(false)),
            (ReasoningMode::Enabled, Some(true)),
        ] {
            let mut request = request();
            request.options.reasoning = mode;
            let mut builder = build_request(request).unwrap();
            let RequestMessage::Chat {
                enable_thinking,
                messages,
                ..
            } = builder.take_messages()
            else {
                panic!("Expected text chat");
            };
            assert_eq!(enable_thinking, expected);
            assert_eq!(messages.len(), 1);
        }
    }

    #[test]
    fn maps_all_structured_formats_to_the_owning_schema_and_enforces_budget() {
        for format in [
            GenerationFormat::Text,
            GenerationFormat::ImageScene,
            GenerationFormat::SentencePair,
            GenerationFormat::SentenceTransformation,
            GenerationFormat::TranslationEvaluation,
            GenerationFormat::StoryBuilder,
            GenerationFormat::StorySentences,
            GenerationFormat::ReadingComprehension,
            GenerationFormat::ConversationPractice,
            GenerationFormat::DialogueResponse,
        ] {
            let mut request = request();
            request.format = format.clone();
            request.options.temperature = 0.0;
            request.options.max_output_tokens = 17;
            let mut builder = build_request(request).unwrap();
            assert!(!builder.truncate_sequence());
            assert_eq!(builder.take_sampling_params().max_len, Some(17));
            match (builder.take_constraint(), schema_for(&format)) {
                (Constraint::None, None) => (),
                (Constraint::JsonSchema(actual), Some(expected)) => assert_eq!(actual, expected),
                _ => panic!("Incorrect structured generation constraint"),
            }
        }
    }

    #[test]
    fn incomplete_generation_and_invalid_json_never_emit_complete() {
        for (format, reason, content) in [
            (GenerationFormat::Text, "length", "partial"),
            (GenerationFormat::StorySentences, "stop", "{}"),
            (GenerationFormat::Text, "stop", "<think>unfinished"),
        ] {
            let mut output = Output {
                splitter: ReasoningSplitter::default(),
                structured: StructuredOutput::new(format),
                bytes: 0,
                tools: ToolOutput::default(),
            };
            let mut events = Vec::new();
            for event in output.splitter.push(content) {
                output.emit(event, &mut |event| events.push(event)).unwrap();
            }
            assert!(
                output
                    .finish(reason, &mut |event| events.push(event))
                    .is_err()
            );
            assert!(!events.contains(&GenerationEvent::Complete));
        }
    }

    #[test]
    fn successful_output_preserves_reasoning_and_completes_once() {
        let mut output = Output {
            splitter: ReasoningSplitter::default(),
            structured: StructuredOutput::new(GenerationFormat::Text),
            bytes: 0,
            tools: ToolOutput::default(),
        };
        let mut events = Vec::new();
        for event in output.splitter.push("<think>分析</think>你好") {
            output.emit(event, &mut |event| events.push(event)).unwrap();
        }
        output
            .finish("stop", &mut |event| events.push(event))
            .unwrap();
        assert_eq!(
            events,
            vec![
                GenerationEvent::Reasoning("分析".into()),
                GenerationEvent::Content("你好".into()),
                GenerationEvent::Complete
            ]
        );
    }

    #[tokio::test]
    async fn observes_cancellation_without_waiting_for_a_model_chunk() {
        let cancellation = GenerationCancellation::default();
        let signal = cancellation.clone();
        let task = tokio::spawn(async move {
            cancelled(&signal).await;
        });
        tokio::task::yield_now().await;
        cancellation.cancel();
        tokio::time::timeout(Duration::from_millis(250), task)
            .await
            .unwrap()
            .unwrap();
    }
}
