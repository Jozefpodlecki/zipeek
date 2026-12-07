use std::{sync::Arc, time::Duration};

use mistralrs::{
    Constraint, DeviceLayerMapMetadata, DeviceMapMetadata, GgufModelBuilder, Model, RequestBuilder,
    Response, TextMessageRole, TokenSource,
};
use zipeek_ai_core::{
    ChatRole, GenerationBackend, GenerationCancellation, GenerationError, GenerationEvent,
    GenerationFuture, GenerationRequest, ReasoningMode,
};

use super::{
    config::LocalModelConfig, reasoning::ReasoningSplitter, structured_output::StructuredOutput,
};
use crate::contract_schema::schema_for;

#[derive(Clone)]
pub struct LocalModel(Arc<Model>);

impl LocalModel {
    pub async fn load(config: LocalModelConfig) -> Result<Self, String> {
        let path = super::ModelPath::new(config.path)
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
        tokio::task::spawn_blocking(move || {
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
            tokio::runtime::Handle::current()
                .block_on(builder.build())
                .map(|model| Self(Arc::new(model)))
                .map_err(|error| error.to_string())
        })
        .await
        .map_err(|error| error.to_string())?
    }
}

fn build_request(request: GenerationRequest) -> Result<RequestBuilder, GenerationError> {
    request.validate()?;
    let mut builder = RequestBuilder::new().with_truncate_sequence(false);
    for message in request.messages {
        let role = match message.role {
            ChatRole::System => TextMessageRole::System,
            ChatRole::User => TextMessageRole::User,
            ChatRole::Assistant => TextMessageRole::Assistant,
        };
        builder = builder.add_message(role, message.content);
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
}

impl Output {
    fn emit(
        &mut self,
        event: GenerationEvent,
        on_event: &mut (dyn FnMut(GenerationEvent) + Send),
    ) -> Result<(), GenerationError> {
        let text = match &event {
            GenerationEvent::Content(text) | GenerationEvent::Reasoning(text) => text,
            GenerationEvent::Complete => {
                return Err(GenerationError::Backend(
                    "Unexpected completion marker".into(),
                ));
            }
        };
        self.bytes = self.bytes.checked_add(text.len()).ok_or_else(|| {
            GenerationError::Backend("Model output exceeds response limit".into())
        })?;
        if self.bytes > 4 * 1024 * 1024 {
            return Err(GenerationError::Backend(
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
        if reason != "stop" {
            return Err(GenerationError::Backend(format!(
                "Model did not complete its response: {reason}"
            )));
        }
        for event in std::mem::take(&mut self.splitter)
            .finish()
            .map_err(|message| GenerationError::Backend(message.into()))?
        {
            self.emit(event, on_event)?;
        }
        self.structured.validate()?;
        on_event(GenerationEvent::Complete);
        Ok(())
    }
}

impl GenerationBackend for LocalModel {
    fn generate<'a>(
        &'a self,
        request: GenerationRequest,
        cancellation: GenerationCancellation,
        on_event: &'a mut (dyn FnMut(GenerationEvent) + Send),
    ) -> GenerationFuture<'a> {
        Box::pin(async move {
            let mut output = Output {
                splitter: ReasoningSplitter::default(),
                structured: StructuredOutput::new(request.format.clone()),
                bytes: 0,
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
                        for choice in chunk.choices {
                            if choice.index != 0 {
                                return Err(GenerationError::Backend(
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
                        return Err(GenerationError::Backend(
                            "Model stream ended without a completion marker".into(),
                        ));
                    }
                    _ => {
                        return Err(GenerationError::Backend(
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
    use super::*;
    use mistralrs::{RequestLike, RequestMessage};
    use zipeek_ai_core::{ChatMessage, GenerationFormat, GenerationOptions};

    fn request() -> GenerationRequest {
        GenerationRequest {
            model: "local-gguf".into(),
            messages: vec![ChatMessage {
                role: ChatRole::User,
                content: "你好".into(),
            }],
            options: GenerationOptions::default(),
            format: GenerationFormat::Text,
        }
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
            GenerationFormat::Matching,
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
            (GenerationFormat::Matching, "stop", "{}"),
            (GenerationFormat::Text, "stop", "<think>unfinished"),
        ] {
            let mut output = Output {
                splitter: ReasoningSplitter::default(),
                structured: StructuredOutput::new(format),
                bytes: 0,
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
