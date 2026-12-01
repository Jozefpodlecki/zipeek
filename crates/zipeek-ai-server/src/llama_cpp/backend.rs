use std::{num::NonZeroU32, sync::Arc};

use super::{
    config::LocalModelConfig,
    scene_output::{StructuredOutput, grammar_for},
    reasoning::ReasoningSplitter,
    utf8_decoder::Utf8Decoder,
};
use llama_cpp_2::{
    context::params::LlamaContextParams,
    llama_backend::LlamaBackend,
    llama_batch::LlamaBatch,
    model::{LlamaChatMessage, LlamaModel, params::LlamaModelParams},
    sampling::LlamaSampler,
};
use zipeek_ai_core::{
    ChatRole, GenerationBackend, GenerationCancellation, GenerationError, GenerationEvent,
    GenerationFormat, GenerationFuture, GenerationRequest, ReasoningMode,
};

#[derive(Clone)]
pub struct LocalLlama(Arc<LocalLlamaInner>);

struct LocalLlamaInner {
    model: LlamaModel,
    backend: LlamaBackend,
    context_tokens: u32,
}

impl LocalLlama {
    pub async fn load(config: LocalModelConfig) -> Result<Self, String> {
        tokio::task::spawn_blocking(move || {
            let mut backend = LlamaBackend::init().map_err(|error| error.to_string())?;
            backend.void_logs();
            let params = LlamaModelParams::default().with_n_gpu_layers(config.gpu_layers);
            let model = LlamaModel::load_from_file(&backend, &config.path, &params)
                .map_err(|error| error.to_string())?;
            Ok(Self(Arc::new(LocalLlamaInner {
                model,
                backend,
                context_tokens: config.context_tokens,
            })))
        })
        .await
        .map_err(|error| error.to_string())?
    }
}

fn ensure_reasoning_mode_supported(mode: ReasoningMode) -> Result<(), GenerationError> {
    match mode {
        ReasoningMode::Auto => Ok(()),
        ReasoningMode::Disabled | ReasoningMode::Enabled => Err(GenerationError::InvalidRequest(
            "Explicit reasoning control is unsupported by this llama.cpp chat-template API; use reasoning=auto",
        )),
    }
}

fn prompt_for_model(
    model: &LlamaModel,
    request: &GenerationRequest,
) -> Result<String, GenerationError> {
    let template = model.chat_template(None).map_err(|error| {
        GenerationError::Backend(format!("GGUF chat template unavailable: {error}"))
    })?;
    let messages = request
        .messages
        .iter()
        .map(|message| {
            let role = match message.role {
                ChatRole::System => "system",
                ChatRole::User => "user",
                ChatRole::Assistant => "assistant",
            };
            LlamaChatMessage::new(role.to_owned(), message.content.clone())
                .map_err(|error| GenerationError::Backend(error.to_string()))
        })
        .collect::<Result<Vec<_>, _>>()?;
    model
        .apply_chat_template(&template, &messages, true)
        .map_err(|error| {
            GenerationError::Backend(format!("Cannot render model chat template: {error}"))
        })
}

fn produce(
    engine: &LocalLlama,
    request: GenerationRequest,
    cancellation: GenerationCancellation,
    sender: tokio::sync::mpsc::Sender<GenerationEvent>,
) -> Result<(), GenerationError> {
    request.validate()?;
    ensure_reasoning_mode_supported(request.options.reasoning)?;
    let engine = &engine.0;
    let prompt = prompt_for_model(&engine.model, &request)?;
    let tokens = engine.model.vocab().tokenize(prompt.as_bytes(), true, true);
    let output_limit = request.options.max_output_tokens;
    eprintln!(
        "[ai-server] inference format={:?} prompt_tokens={} output_budget={} grammar_required={}",
        request.format,
        tokens.len(),
        output_limit,
        request.format != GenerationFormat::Text
    );
    let prompt_limit = engine.context_tokens.saturating_sub(output_limit);
    if tokens.is_empty() || tokens.len() as u32 > prompt_limit {
        return Err(GenerationError::InvalidRequest(
            "prompt exceeds configured context budget",
        ));
    }
    let context_params = LlamaContextParams::default()
        .with_n_ctx(NonZeroU32::new(engine.context_tokens))
        .with_n_batch(512);
    let mut context = engine
        .model
        .new_context(&engine.backend, context_params)
        .map_err(|error| GenerationError::Backend(error.to_string()))?;
    let mut position = 0_i32;
    for chunk in tokens.chunks(512) {
        if cancellation.is_cancelled() {
            return Err(GenerationError::Cancelled);
        }
        let mut batch = LlamaBatch::new(512, 1);
        for (index, token) in chunk.iter().enumerate() {
            let last = position as usize + index + 1 == tokens.len();
            batch
                .add(*token, position + index as i32, &[0], last)
                .map_err(|error| GenerationError::Backend(error.to_string()))?;
        }
        context
            .decode(&mut batch)
            .map_err(|error| GenerationError::Backend(error.to_string()))?;
        position += chunk.len() as i32;
    }
    let distribution = if request.options.temperature <= 0.0 {
        LlamaSampler::greedy()
    } else {
        LlamaSampler::chain(
            [
                LlamaSampler::temp(request.options.temperature),
                LlamaSampler::dist(42),
            ],
            false,
        )
    };
    let mut sampler = if let Some(grammar_text) =
        grammar_for(&request.format).map_err(GenerationError::Backend)?
    {
        let grammar =
            LlamaSampler::grammar(&engine.model, &grammar_text, "root").map_err(|error| {
                GenerationError::Backend(format!("structured output grammar unavailable: {error}"))
            })?;
        LlamaSampler::chain([grammar, distribution], false)
    } else {
        distribution
    };
    let mut decoder = Utf8Decoder::default();
    let mut splitter = ReasoningSplitter::default();
    let mut structured = StructuredOutput::new(request.format.clone());
    let mut finished = false;
    let mut finish_reason = "output_limit";
    for _ in 0..output_limit {
        if cancellation.is_cancelled() {
            return Err(GenerationError::Cancelled);
        }
        let token = sampler.sample(&context, -1);
        if engine.model.vocab().is_eog(token) {
            finished = true;
            finish_reason = "end_of_generation";
            break;
        }
        let piece = engine.model.vocab().token_to_piece(token, false, None);
        let mut completed_structured = false;
        if let Some(text) = decoder.push(&piece)? {
            for event in splitter.push(&text) {
                if let GenerationEvent::Content(content) = &event {
                    if request.format != GenerationFormat::Text {
                        completed_structured |= structured.append(content);
                    }
                }
                if sender.blocking_send(event).is_err() {
                    return Err(GenerationError::Cancelled);
                }
            }
        }
        if completed_structured {
            finished = true;
            finish_reason = "structured_json_complete";
            break;
        }
        let mut batch = LlamaBatch::new(1, 1);
        batch
            .add(token, position, &[0], true)
            .map_err(|error| GenerationError::Backend(error.to_string()))?;
        context
            .decode(&mut batch)
            .map_err(|error| GenerationError::Backend(error.to_string()))?;
        position += 1;
    }
    eprintln!(
        "[ai-server] inference_finish format={:?} reason={finish_reason} output_budget={output_limit}",
        request.format
    );
    if !finished {
        return Err(GenerationError::Backend(
            "model reached the output token limit before completing its response".into(),
        ));
    }
    if !decoder.is_complete() {
        return Err(GenerationError::Backend(
            "Invalid model UTF-8 output".into(),
        ));
    }
    for event in splitter.finish().map_err(|message| {
        GenerationError::Backend(message.into())
    })? {
        if sender.blocking_send(event).is_err() {
            return Err(GenerationError::Cancelled);
        }
    }
    if sender.blocking_send(GenerationEvent::Complete).is_err() {
        return Err(GenerationError::Cancelled);
    }
    Ok(())
}

#[cfg(test)]
mod reasoning_mode_tests {
    use super::*;

    #[test]
    fn explicit_reasoning_modes_never_silently_fall_back() {
        assert!(ensure_reasoning_mode_supported(ReasoningMode::Auto).is_ok());
        for mode in [ReasoningMode::Disabled, ReasoningMode::Enabled] {
            let error = ensure_reasoning_mode_supported(mode).unwrap_err();
            assert!(error.to_string().contains("unsupported"));
        }
    }
}

impl GenerationBackend for LocalLlama {
    fn generate<'a>(
        &'a self,
        request: GenerationRequest,
        cancellation: GenerationCancellation,
        on_event: &'a mut (dyn FnMut(GenerationEvent) + Send),
    ) -> GenerationFuture<'a> {
        Box::pin(async move {
            let (sender, mut receiver) = tokio::sync::mpsc::channel(16);
            let task_cancellation = cancellation.clone();
            let engine = LocalLlama::clone(self);
            let task = tokio::task::spawn_blocking(move || {
                produce(&engine, request, task_cancellation, sender)
            });
            while let Some(event) = receiver.recv().await {
                if cancellation.is_cancelled() {
                    break;
                }
                on_event(event);
            }
            if cancellation.is_cancelled() {
                return Err(GenerationError::Cancelled);
            }
            task.await
                .map_err(|error| GenerationError::Backend(error.to_string()))?
        })
    }
}
