use mpsc::Sender;
use std::sync::Arc;
use zipeek_ai_core::ToolChoice;

use tokio::sync::{OwnedSemaphorePermit, mpsc};
use zipeek_ai_core::{
    ChatMessage, ChatRole, GenerationBackend, GenerationCancellation, GenerationError,
    GenerationEvent, GenerationFormat, GenerationOptions, GenerationRequest, ReasoningMode,
};
use zipeek_ai_protocol::realtime::{
    RealtimeFormat, RealtimeGenerationRequest, RealtimeReasoningMode, RealtimeRole,
};

pub(super) const MAX_DELTA_BYTES: usize = 2 * 1024;
pub(super) const MAX_OUTPUT_BYTES: usize = 4 * 1024 * 1024;

pub(super) enum WorkerEvent {
    Content {
        id: String,
        text: String,
    },
    Reasoning {
        id: String,
        text: String,
    },
    Finished {
        id: String,
        result: Result<(), GenerationError>,
        completed: bool,
        has_content: bool,
    },
}

fn generation_request(model: String, input: RealtimeGenerationRequest) -> GenerationRequest {
    let messages = input
        .messages
        .into_iter()
        .map(|message| ChatMessage {
            role: match message.role {
                RealtimeRole::System => ChatRole::System,
                RealtimeRole::User => ChatRole::User,
                RealtimeRole::Assistant => ChatRole::Assistant,
            },
            content: message.content,
            tool_calls: vec![],
            tool_call_id: None,
        })
        .collect();
    let mut options = GenerationOptions::default();
    if let Some(tokens) = input.max_output_tokens {
        options.max_output_tokens = tokens;
    }
    if let Some(temperature) = input.temperature {
        options.temperature = temperature;
    }
    options.reasoning = match input.reasoning {
        RealtimeReasoningMode::Auto => ReasoningMode::Auto,
        RealtimeReasoningMode::Disabled => ReasoningMode::Disabled,
        RealtimeReasoningMode::Enabled => ReasoningMode::Enabled,
    };
    let format = match input.format {
        RealtimeFormat::Text => GenerationFormat::Text,
        RealtimeFormat::SentencePair => GenerationFormat::SentencePair,
        RealtimeFormat::TranslationEvaluation => GenerationFormat::TranslationEvaluation,
        RealtimeFormat::ConversationPractice => GenerationFormat::ConversationPractice,
        RealtimeFormat::StoryBuilder => GenerationFormat::StoryBuilder,
        RealtimeFormat::ReadingComprehension => GenerationFormat::ReadingComprehension,
    };
    GenerationRequest {
        model,
        messages,
        options,
        format,
        tools: vec![],
        tool_choice: ToolChoice::Auto,
    }
}

pub(super) fn spawn_generation(
    backend: Arc<dyn GenerationBackend>,
    model: String,
    sender: Sender<WorkerEvent>,
    request_id: String,
    input: RealtimeGenerationRequest,
    cancellation: GenerationCancellation,
    permit: OwnedSemaphorePermit,
) {
    tokio::spawn(async move {
        let _permit = permit;
        let request = generation_request(model, input);
        let mut completed = false;
        let mut has_content = false;
        let mut bytes = 0usize;
        let mut overflow = false;
        let mut invalid_sequence = false;

        let result = backend
            .generate(request, cancellation.clone(), &mut |event| {
                if cancellation.is_cancelled() {
                    return;
                }

                match event {
                    GenerationEvent::ToolCalls(_) => {
                        invalid_sequence = true;
                        cancellation.cancel();
                    }
                    GenerationEvent::Complete if completed => {
                        invalid_sequence = true;
                        cancellation.cancel();
                    }
                    GenerationEvent::Complete => completed = true,
                    GenerationEvent::Content(_) | GenerationEvent::Reasoning(_) if completed => {
                        invalid_sequence = true;
                        cancellation.cancel();
                    }
                    GenerationEvent::Reasoning(text) => {
                        bytes = bytes.saturating_add(text.len());
                        if text.len() > MAX_DELTA_BYTES
                            || bytes > MAX_OUTPUT_BYTES
                            || sender
                                .try_send(WorkerEvent::Reasoning {
                                    id: request_id.clone(),
                                    text,
                                })
                                .is_err()
                        {
                            overflow = true;
                            cancellation.cancel();
                        }
                    }
                    GenerationEvent::Content(text) => {
                        has_content |= !text.trim().is_empty();
                        bytes = bytes.saturating_add(text.len());

                        if text.len() > MAX_DELTA_BYTES
                            || bytes > MAX_OUTPUT_BYTES
                            || sender
                                .try_send(WorkerEvent::Content {
                                    id: request_id.clone(),
                                    text,
                                })
                                .is_err()
                        {
                            overflow = true;
                            cancellation.cancel();
                        }
                    }
                }
            })
            .await;

        let result = if invalid_sequence {
            Err(GenerationError::Backend(
                "model emitted events after completion".into(),
            ))
        } else if overflow {
            Err(GenerationError::Backend(
                "realtime output limit or consumer capacity exceeded".into(),
            ))
        } else {
            result
        };

        let _ = sender
            .send(WorkerEvent::Finished {
                id: request_id,
                result,
                completed,
                has_content,
            })
            .await;
    });
}

#[cfg(test)]
mod tests {
    use super::generation_request;
    use crate::contract_schema::schema_for;
    use zipeek_ai_core::{GenerationFormat, ReasoningMode};
    use zipeek_ai_protocol::realtime::{
        RealtimeFormat, RealtimeGenerationRequest, RealtimeMessage, RealtimeReasoningMode,
        RealtimeRole,
    };

    #[test]
    fn reasoning_modes_map_into_core_options() {
        for (mode, expected) in [
            (RealtimeReasoningMode::Auto, ReasoningMode::Auto),
            (RealtimeReasoningMode::Disabled, ReasoningMode::Disabled),
            (RealtimeReasoningMode::Enabled, ReasoningMode::Enabled),
        ] {
            let request = generation_request(
                "local-gguf".into(),
                RealtimeGenerationRequest {
                    messages: vec![RealtimeMessage {
                        role: RealtimeRole::User,
                        content: "你好".into(),
                    }],
                    format: RealtimeFormat::Text,
                    max_output_tokens: None,
                    temperature: None,
                    reasoning: mode,
                },
            );
            assert_eq!(request.options.reasoning, expected);
        }
    }

    #[test]
    fn translation_formats_select_the_existing_structured_contracts() {
        for (format, expected) in [
            (RealtimeFormat::SentencePair, GenerationFormat::SentencePair),
            (
                RealtimeFormat::TranslationEvaluation,
                GenerationFormat::TranslationEvaluation,
            ),
        ] {
            let request = generation_request(
                "local-gguf".into(),
                RealtimeGenerationRequest {
                    messages: vec![RealtimeMessage {
                        role: RealtimeRole::User,
                        content: "Translate this sentence".into(),
                    }],
                    format,
                    max_output_tokens: Some(512),
                    temperature: Some(0.2),
                    reasoning: RealtimeReasoningMode::Auto,
                },
            );
            assert_eq!(request.format, expected);
            assert!(schema_for(&request.format).is_some());
            assert_eq!(request.options.max_output_tokens, 512);
            assert!(request.validate().is_ok());
        }
    }
}
