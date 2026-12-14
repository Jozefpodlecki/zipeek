use mpsc::Sender;
use mpsc::error::TrySendError;
use std::{
    convert::Infallible,
    sync::atomic::{AtomicU64, Ordering},
    time::Instant,
};

static COMPLETION_SEQUENCE: AtomicU64 = AtomicU64::new(1);

use axum::{
    Json,
    extract::State,
    http::StatusCode,
    response::{
        IntoResponse, Response,
        sse::{Event, Sse},
    },
};
use futures_util::stream;
use serde_json::json;
use tokio::sync::mpsc;
use zipeek_ai_core::{
    GenerationCancellation, GenerationError, GenerationEvent, GenerationFormat, ToolSupport,
};
use zipeek_ai_protocol::failure::{AiFailure, AiFailureClass};

use crate::{
    AiServer,
    failure::generation_failure,
    request::{CompletionRequest, failure_response, rejection, validate_request},
    tool_output::ToolOutput,
};

const MAX_OUTPUT_BYTES: usize = 4 * 1024 * 1024;
const MAX_SSE_CHUNK_BYTES: usize = 64 * 1024;
const SSE_BUFFER_EVENTS: usize = 32;

struct CancelOnDrop(GenerationCancellation);

impl Drop for CancelOnDrop {
    fn drop(&mut self) {
        self.0.cancel();
    }
}

fn backend_status(error: &GenerationError) -> StatusCode {
    match error {
        GenerationError::InvalidRequest(_) => StatusCode::BAD_REQUEST,
        GenerationError::ModelUnavailable(_) => StatusCode::NOT_FOUND,
        GenerationError::Cancelled => StatusCode::SERVICE_UNAVAILABLE,
        GenerationError::UnsupportedCapability(_) => StatusCode::NOT_IMPLEMENTED,
        GenerationError::Backend(_)
        | GenerationError::InvalidResponse(_)
        | GenerationError::OutputLimit(_) => StatusCode::BAD_GATEWAY,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StreamLimit {
    OutputBytes,
    ChunkBytes,
    Backpressure,
}

impl StreamLimit {
    fn message(self) -> &'static str {
        match self {
            Self::OutputBytes => "model output exceeded response limit",
            Self::ChunkBytes => "model produced an oversized streaming chunk",
            Self::Backpressure => "client cannot keep up with the model output",
        }
    }
}

struct StreamWriter {
    sender: Sender<Event>,
    cancellation: GenerationCancellation,
    bytes: usize,
    completed: bool,
    has_content: bool,
    content_bytes: usize,
    reasoning_chars: usize,
    reasoning_reported: usize,
    limit: Option<StreamLimit>,
    invalid_sequence: Option<&'static str>,
    tools: ToolOutput,
}

impl StreamWriter {
    fn new(sender: Sender<Event>, cancellation: GenerationCancellation) -> Self {
        Self {
            sender,
            cancellation,
            bytes: 0,
            completed: false,
            has_content: false,
            content_bytes: 0,
            reasoning_chars: 0,
            reasoning_reported: 0,
            limit: None,
            invalid_sequence: None,
            tools: ToolOutput::default(),
        }
    }

    fn push(&mut self, event: GenerationEvent) {
        if self.cancellation.is_cancelled() {
            return;
        }
        let content = match event {
            GenerationEvent::ToolCalls(calls) => {
                if self.completed {
                    self.invalid_sequence = Some("model emitted calls after completion");
                } else if let Err(error) = self.tools.accept(calls) {
                    self.invalid_sequence = Some(error);
                } else {
                    let calls = self.tools.calls.clone();
                    for (index, call) in calls.iter().enumerate() {
                        let mut remaining = call.function.arguments.as_str();
                        let mut first = true;
                        while !remaining.is_empty() {
                            let mut end = remaining.len().min(8192);
                            while !remaining.is_char_boundary(end) {
                                end -= 1;
                            }
                            let (part, rest) = remaining.split_at(end);
                            remaining = rest;
                            let delta = if first {
                                json!({"index":index,"id":call.id,"type":"function","function":{"name":call.function.name,"arguments":part}})
                            } else {
                                json!({"index":index,"function":{"arguments":part}})
                            };
                            first = false;
                            let payload = json!({"choices":[{"index":0,"delta":{"tool_calls":[delta]},"finish_reason":null}]}).to_string();
                            self.bytes = self.bytes.saturating_add(payload.len());
                            if self.bytes > MAX_OUTPUT_BYTES {
                                self.stop(StreamLimit::OutputBytes);
                                return;
                            }
                            match self.sender.try_send(Event::default().data(payload)) {
                                Ok(()) => {}
                                Err(TrySendError::Full(_)) => {
                                    self.stop(StreamLimit::Backpressure);
                                    return;
                                }
                                Err(TrySendError::Closed(_)) => {
                                    self.cancellation.cancel();
                                    return;
                                }
                            }
                        }
                    }
                }
                if self.invalid_sequence.is_some() {
                    self.cancellation.cancel();
                }
                return;
            }
            GenerationEvent::Complete if self.completed => {
                self.invalid_sequence = Some("model emitted multiple completion markers");
                self.cancellation.cancel();
                return;
            }
            GenerationEvent::Complete => {
                self.completed = true;
                return;
            }
            GenerationEvent::Reasoning(_) if self.completed => {
                self.invalid_sequence = Some("model emitted reasoning after completion");
                self.cancellation.cancel();
                return;
            }
            GenerationEvent::Reasoning(text) => {
                self.reasoning_chars = self.reasoning_chars.saturating_add(text.chars().count());
                if self.reasoning_reported == 0
                    || self.reasoning_chars.saturating_sub(self.reasoning_reported) >= 2048
                {
                    self.reasoning_reported = self.reasoning_chars;
                    let payload = json!({"choices":[{"index":0,"delta":{"reasoning_chars":self.reasoning_chars},"finish_reason":null}]});
                    match self
                        .sender
                        .try_send(Event::default().data(payload.to_string()))
                    {
                        Ok(()) => {}
                        Err(TrySendError::Full(_)) => self.stop(StreamLimit::Backpressure),
                        Err(TrySendError::Closed(_)) => self.cancellation.cancel(),
                    }
                }
                return;
            }
            GenerationEvent::Content(_) if self.completed => {
                self.invalid_sequence = Some("model emitted content after completion");
                self.cancellation.cancel();
                return;
            }
            GenerationEvent::Content(content) => content,
        };
        self.has_content |= !content.trim().is_empty();
        self.content_bytes = self.content_bytes.saturating_add(content.len());
        if content.len() > MAX_SSE_CHUNK_BYTES {
            self.stop(StreamLimit::ChunkBytes);
            return;
        }
        self.bytes = self.bytes.saturating_add(content.len());
        if self.bytes > MAX_OUTPUT_BYTES {
            self.stop(StreamLimit::OutputBytes);
            return;
        }
        let payload =
            json!({"choices":[{"index":0,"delta":{"content":content},"finish_reason":null}]});
        match self
            .sender
            .try_send(Event::default().data(payload.to_string()))
        {
            Ok(()) => {}
            Err(TrySendError::Full(_)) => self.stop(StreamLimit::Backpressure),
            Err(TrySendError::Closed(_)) => self.cancellation.cancel(),
        }
    }

    fn stop(&mut self, reason: StreamLimit) {
        self.limit = Some(reason);
        self.cancellation.cancel();
    }

    async fn finish(self, result: Result<(), GenerationError>) {
        if self.sender.is_closed() {
            return;
        }
        let failure = if let Some(message) = self.invalid_sequence {
            Some(AiFailure::new(AiFailureClass::InvalidResponse, message))
        } else if let Some(limit) = self.limit {
            let class = match limit {
                StreamLimit::OutputBytes | StreamLimit::ChunkBytes => AiFailureClass::OutputLimit,
                StreamLimit::Backpressure => AiFailureClass::InvalidResponse,
            };
            Some(AiFailure::new(class, limit.message()))
        } else if let Err(error) = result {
            Some(generation_failure(&error))
        } else if !self.completed {
            Some(AiFailure::new(
                AiFailureClass::InvalidResponse,
                "model finished without a completion marker",
            ))
        } else if let Some(error) = self.tools.finish_error() {
            Some(AiFailure::new(AiFailureClass::InvalidResponse, error))
        } else if !self.has_content && self.tools.calls.is_empty() {
            Some(AiFailure::new(
                AiFailureClass::EmptyCompletion,
                "model returned an empty response",
            ))
        } else {
            None
        };
        let payload = if let Some(failure) = failure {
            json!({"error":{"message":failure.detail,"code":failure.class}})
        } else {
            json!({"choices":[{"index":0,"delta":{},"finish_reason":self.tools.finish_reason()}]})
        };
        if self
            .sender
            .send(Event::default().data(payload.to_string()))
            .await
            .is_ok()
        {
            let _ = self.sender.send(Event::default().data("[DONE]")).await;
        }
    }
}

struct BufferedCompletion {
    output: String,
    reasoning_chars: usize,
    tools: ToolOutput,
    complete: bool,
    failure: Option<AiFailure>,
    cancellation: GenerationCancellation,
}

impl BufferedCompletion {
    fn new(cancellation: GenerationCancellation) -> Self {
        Self {
            output: String::new(),
            reasoning_chars: 0,
            tools: ToolOutput::default(),
            complete: false,
            failure: None,
            cancellation,
        }
    }

    fn push(&mut self, event: GenerationEvent) {
        if self.failure.is_some() || self.cancellation.is_cancelled() {
            return;
        }
        match event {
            GenerationEvent::ToolCalls(calls) => {
                if self.complete {
                    self.fail(
                        AiFailureClass::InvalidResponse,
                        "model emitted calls after completion",
                    );
                } else if let Err(error) = self.tools.accept(calls) {
                    self.fail(AiFailureClass::InvalidResponse, error);
                } else if self.output.len() + self.tools.bytes > MAX_OUTPUT_BYTES {
                    self.fail(
                        AiFailureClass::OutputLimit,
                        "model output exceeded the response limit",
                    );
                }
            }
            GenerationEvent::Reasoning(_) if self.complete => {
                self.fail(
                    AiFailureClass::InvalidResponse,
                    "model emitted reasoning after completion",
                );
            }
            GenerationEvent::Reasoning(text) => {
                self.reasoning_chars = self.reasoning_chars.saturating_add(text.chars().count());
            }
            GenerationEvent::Content(_) if self.complete => {
                self.fail(
                    AiFailureClass::InvalidResponse,
                    "model emitted content after completion",
                );
            }
            GenerationEvent::Content(chunk) => {
                if chunk.len()
                    > MAX_OUTPUT_BYTES.saturating_sub(self.output.len() + self.tools.bytes)
                {
                    self.fail(
                        AiFailureClass::OutputLimit,
                        "model output exceeded the response limit",
                    );
                } else {
                    self.output.push_str(&chunk);
                }
            }
            GenerationEvent::Complete if self.complete => {
                self.fail(
                    AiFailureClass::InvalidResponse,
                    "model emitted multiple completion markers",
                );
            }
            GenerationEvent::Complete => self.complete = true,
        }
    }

    fn fail(&mut self, class: AiFailureClass, message: &'static str) {
        self.failure = Some(AiFailure::new(class, message));
        self.cancellation.cancel();
    }

    fn into_response(self, result: Result<(), GenerationError>) -> Response {
        if let Some(failure) = self.failure {
            return failure_response(StatusCode::BAD_GATEWAY, failure);
        }
        if let Err(error) = result {
            return failure_response(backend_status(&error), generation_failure(&error));
        }
        if !self.complete {
            return failure_response(
                StatusCode::BAD_GATEWAY,
                AiFailure::new(
                    AiFailureClass::InvalidResponse,
                    "model finished without a completion marker",
                ),
            );
        }
        if let Some(error) = self.tools.finish_error() {
            return failure_response(
                StatusCode::BAD_GATEWAY,
                AiFailure::new(AiFailureClass::InvalidResponse, error),
            );
        }
        if self.output.trim().is_empty() && self.tools.calls.is_empty() {
            return failure_response(
                StatusCode::BAD_GATEWAY,
                AiFailure::new(
                    AiFailureClass::EmptyCompletion,
                    "model returned an empty response",
                ),
            );
        }
        let mut message = json!({"role":"assistant", "content": if self.output.is_empty() {None} else {Some(&self.output)}});
        if !self.tools.calls.is_empty() {
            message["tool_calls"] = json!(self.tools.calls);
        }
        Json(json!({
            "object": "chat.completion",
            "choices": [{
                "index": 0,
                "message": message,
                "finish_reason": self.tools.finish_reason()
            }]
        }))
        .into_response()
    }
}

pub(super) async fn completions(
    State(state): State<AiServer>,
    Json(raw): Json<CompletionRequest>,
) -> Response {
    let (request, streaming) = match validate_request(raw, &state.model) {
        Ok(request) => request,
        Err(error) => {
            tracing::warn!(
                event = "rejected",
                category = error.category(),
                "Completion request rejected"
            );
            return rejection(error.status(), error.detail());
        }
    };
    let has_tool_history = request
        .messages
        .iter()
        .any(|message| !message.tool_calls.is_empty() || message.tool_call_id.is_some());
    if (!request.tools.is_empty() || has_tool_history)
        && state.backend.tool_support() == ToolSupport::Unsupported
    {
        return rejection(
            StatusCode::NOT_IMPLEMENTED,
            "unsupported capability: backend does not support native tool calling",
        );
    }
    let request_id = COMPLETION_SEQUENCE.fetch_add(1, Ordering::Relaxed);
    let started = Instant::now();
    let format = match &request.format {
        GenerationFormat::JsonSchema { name, .. } => format!("json_schema:{name}"),
        format => format!("{format:?}"),
    };
    let budget = request.options.max_output_tokens;
    let prompt_bytes = request
        .messages
        .iter()
        .map(|message| message.content.len())
        .sum::<usize>();
    let mode = if streaming { "sse" } else { "buffered" };
    tracing::info!(request_id, event = "start", mode, format = %format, output_budget = budget,
        messages = request.messages.len(), prompt_bytes, tools = request.tools.len(),
        reasoning = ?request.options.reasoning, "Completion started");
    let permit = match state.slots.clone().try_acquire_owned() {
        Ok(permit) => permit,
        Err(_) => {
            tracing::warn!(
                request_id,
                event = "rejected",
                category = "busy",
                "Completion request rejected"
            );
            return rejection(StatusCode::TOO_MANY_REQUESTS, "model is busy");
        }
    };
    if !streaming {
        let cancellation = GenerationCancellation::default();
        let _cancel_on_drop = CancelOnDrop(cancellation.clone());
        let mut completion = BufferedCompletion::new(cancellation.clone());
        completion.tools = ToolOutput::new(&request);
        let mut first_output_ms = None;
        let result = state
            .backend
            .generate(request, cancellation, &mut |event| {
                if first_output_ms.is_none() && !matches!(&event, GenerationEvent::Complete) {
                    first_output_ms = Some(started.elapsed().as_millis() as u64);
                }
                completion.push(event);
            })
            .await;
        let status = if result.is_err() {
            "backend_error"
        } else if completion.failure.is_some()
            || !completion.complete
            || (completion.output.trim().is_empty() && completion.tools.calls.is_empty())
            || completion.tools.finish_error().is_some()
        {
            "incomplete"
        } else {
            "complete"
        };
        tracing::info!(request_id, event = "finish", status,
            finish_reason = %completion.tools.finish_reason(), content_bytes = completion.output.len(),
            reasoning_chars = completion.reasoning_chars, tool_calls = completion.tools.calls.len(),
            first_output_ms = ?first_output_ms, failure_class = ?result.as_ref().err().map(|error| generation_failure(error).class),
            duration_ms = started.elapsed().as_millis() as u64, "Completion finished");
        drop(permit);
        return completion.into_response(result);
    }

    let (sender, receiver) = mpsc::channel::<Event>(SSE_BUFFER_EVENTS);
    let cancellation = GenerationCancellation::default();
    let worker_cancellation = cancellation.clone();
    tokio::spawn(async move {
        let _permit = permit;
        let mut writer = StreamWriter::new(sender, worker_cancellation.clone());
        writer.tools = ToolOutput::new(&request);
        let mut first_output_ms = None;
        let result = state
            .backend
            .generate(request, worker_cancellation, &mut |event| {
                if first_output_ms.is_none() && !matches!(&event, GenerationEvent::Complete) {
                    first_output_ms = Some(started.elapsed().as_millis() as u64);
                }
                writer.push(event)
            })
            .await;
        let status = if result.is_err() {
            "backend_error"
        } else if writer.limit.is_some() {
            "stream_limit"
        } else if writer.invalid_sequence.is_some()
            || !writer.completed
            || (!writer.has_content && writer.tools.calls.is_empty())
            || writer.tools.finish_error().is_some()
        {
            "incomplete"
        } else {
            "complete"
        };
        tracing::info!(request_id, event = "finish", status,
            finish_reason = %writer.tools.finish_reason(), content_bytes = writer.content_bytes,
            reasoning_chars = writer.reasoning_chars, tool_calls = writer.tools.calls.len(),
            wire_bytes = writer.bytes, first_output_ms = ?first_output_ms,
            failure_class = ?result.as_ref().err().map(|error| generation_failure(error).class),
            duration_ms = started.elapsed().as_millis() as u64,
            "Completion finished");
        writer.finish(result).await;
    });
    let output = stream::unfold(
        (receiver, CancelOnDrop(cancellation)),
        |(mut receiver, cancellation)| async move {
            receiver
                .recv()
                .await
                .map(|event| (Ok::<Event, Infallible>(event), (receiver, cancellation)))
        },
    );
    Sse::new(output).into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn streaming_reasoning_exposes_bounded_counts_without_private_text() {
        let (sender, mut receiver) = mpsc::channel(SSE_BUFFER_EVENTS);
        let mut writer = StreamWriter::new(sender, GenerationCancellation::default());
        for _ in 0..100 {
            writer.push(GenerationEvent::Reasoning("private".into()));
        }
        writer.push(GenerationEvent::Content("ok".into()));
        writer.push(GenerationEvent::Complete);
        writer.finish(Ok(())).await;
        let mut output = Vec::new();
        while let Some(event) = receiver.recv().await {
            output.push(format!("{event:?}"));
        }
        let output = output.join("\n");
        assert!(!output.contains("private"));
        assert_eq!(output.matches("reasoning_chars").count(), 1);
        assert!(output.contains("[DONE]"));
    }

    #[tokio::test]
    async fn streaming_empty_content_returns_error_not_success() {
        for chunks in [vec![], vec!["  ", "\n", "\t"]] {
            let (sender, mut receiver) = mpsc::channel(SSE_BUFFER_EVENTS);
            let cancellation = GenerationCancellation::default();
            let mut writer = StreamWriter::new(sender, cancellation);
            for chunk in chunks {
                writer.push(GenerationEvent::Content(chunk.to_owned()));
            }
            writer.push(GenerationEvent::Complete);
            writer.finish(Ok(())).await;
            let mut output = Vec::new();
            while let Some(event) = receiver.recv().await {
                output.push(format!("{event:?}"));
            }
            let output = output.join("\n");
            assert!(
                output.contains("model returned an empty response"),
                "{output}"
            );
            assert!(output.contains("empty_completion"), "{output}");
        }
    }

    #[tokio::test]
    async fn streaming_success_needs_nonwhitespace_content_and_completion() {
        let (sender, mut receiver) = mpsc::channel(SSE_BUFFER_EVENTS);
        let cancellation = GenerationCancellation::default();
        let mut writer = StreamWriter::new(sender, cancellation);
        writer.push(GenerationEvent::Content("你".into()));
        writer.push(GenerationEvent::Complete);
        writer.finish(Ok(())).await;
        let mut output = Vec::new();
        while let Some(event) = receiver.recv().await {
            output.push(format!("{event:?}"));
        }
        let output = output.join("\n");
        assert!(output.contains("finish_reason"), "{output}");
        assert!(output.contains("[DONE]"), "{output}");
        assert!(
            !output.contains("model returned an empty response"),
            "{output}"
        );
    }

    #[test]
    fn streaming_rejects_duplicate_completion_and_late_content() {
        for invalid in [
            GenerationEvent::Complete,
            GenerationEvent::Content("late".to_owned()),
        ] {
            let (sender, _receiver) = mpsc::channel(SSE_BUFFER_EVENTS);
            let cancellation = GenerationCancellation::default();
            let mut writer = StreamWriter::new(sender, cancellation.clone());
            writer.push(GenerationEvent::Content("first".to_owned()));
            writer.push(GenerationEvent::Complete);
            writer.push(invalid);
            assert!(writer.invalid_sequence.is_some());
            assert!(cancellation.is_cancelled());
        }
    }

    #[test]
    fn bounded_stream_rejects_overproduction_and_cancels_generation() {
        let (sender, mut receiver) = mpsc::channel(SSE_BUFFER_EVENTS);
        let cancellation = GenerationCancellation::default();
        let mut writer = StreamWriter::new(sender, cancellation.clone());
        for _ in 0..SSE_BUFFER_EVENTS {
            writer.push(GenerationEvent::Content("x".to_owned()));
        }
        assert!(!cancellation.is_cancelled());
        writer.push(GenerationEvent::Content("overflow".to_owned()));
        assert_eq!(writer.limit, Some(StreamLimit::Backpressure));
        assert!(cancellation.is_cancelled());
        assert_eq!(receiver.len(), SSE_BUFFER_EVENTS);
    }

    #[test]
    fn closed_receiver_cancels_producer() {
        let (sender, receiver) = mpsc::channel(SSE_BUFFER_EVENTS);
        drop(receiver);
        let cancellation = GenerationCancellation::default();
        let mut writer = StreamWriter::new(sender, cancellation.clone());
        writer.push(GenerationEvent::Content("hello".to_owned()));
        assert!(cancellation.is_cancelled());
    }

    #[test]
    fn chunk_limit_prevents_large_enqueued_payloads() {
        let (sender, mut receiver) = mpsc::channel(SSE_BUFFER_EVENTS);
        let cancellation = GenerationCancellation::default();
        let mut writer = StreamWriter::new(sender, cancellation.clone());
        writer.push(GenerationEvent::Content(
            "x".repeat(MAX_SSE_CHUNK_BYTES + 1),
        ));
        assert_eq!(writer.limit, Some(StreamLimit::ChunkBytes));
        assert!(receiver.try_recv().is_err());
        assert!(cancellation.is_cancelled());
    }

    #[tokio::test]
    async fn stream_reports_error_without_false_success_marker() {
        let (sender, mut receiver) = mpsc::channel(SSE_BUFFER_EVENTS);
        let cancellation = GenerationCancellation::default();
        let mut writer = StreamWriter::new(sender, cancellation);
        writer.push(GenerationEvent::Content("partial".to_owned()));
        writer
            .finish(Err(GenerationError::Backend("failure".to_owned())))
            .await;
        let _chunk = receiver.recv().await.unwrap();
        let error = receiver.recv().await.unwrap();
        let serialized = format!("{error:?}");
        assert!(serialized.contains("failure"));
        assert!(!serialized.contains("finish_reason"));
        assert!(format!("{:?}", receiver.recv().await.unwrap()).contains("[DONE]"));
    }

    #[tokio::test]
    async fn complete_stream_emits_stop_and_done() {
        let (sender, mut receiver) = mpsc::channel(SSE_BUFFER_EVENTS);
        let cancellation = GenerationCancellation::default();
        let mut writer = StreamWriter::new(sender, cancellation);
        writer.push(GenerationEvent::Content("A complete response".to_owned()));
        writer.push(GenerationEvent::Complete);
        writer.finish(Ok(())).await;
        assert!(format!("{:?}", receiver.recv().await.unwrap()).contains("A complete response"));
        let finished = format!("{:?}", receiver.recv().await.unwrap());
        assert!(finished.contains("finish_reason"));
        assert!(finished.contains("stop"));
        assert!(format!("{:?}", receiver.recv().await.unwrap()).contains("[DONE]"));
    }

    #[test]
    fn buffered_completion_requires_backend_completion_marker() {
        let cancellation = GenerationCancellation::default();
        let mut completion = BufferedCompletion::new(cancellation);
        completion.push(GenerationEvent::Content("partial".to_owned()));
        let response = completion.into_response(Ok(()));
        assert_eq!(response.status(), StatusCode::BAD_GATEWAY);
    }

    #[test]
    fn buffered_completion_rejects_content_after_complete() {
        let cancellation = GenerationCancellation::default();
        let mut completion = BufferedCompletion::new(cancellation.clone());
        completion.push(GenerationEvent::Content("first".to_owned()));
        completion.push(GenerationEvent::Complete);
        completion.push(GenerationEvent::Content("late".to_owned()));
        assert!(cancellation.is_cancelled());
        assert_eq!(
            completion.into_response(Ok(())).status(),
            StatusCode::BAD_GATEWAY
        );
    }

    #[test]
    fn buffered_completion_rejects_repeated_completion() {
        let cancellation = GenerationCancellation::default();
        let mut completion = BufferedCompletion::new(cancellation.clone());
        completion.push(GenerationEvent::Complete);
        completion.push(GenerationEvent::Complete);
        assert!(cancellation.is_cancelled());
        assert_eq!(
            completion.into_response(Ok(())).status(),
            StatusCode::BAD_GATEWAY
        );
    }

    #[test]
    fn buffered_completion_enforces_total_byte_limit() {
        let cancellation = GenerationCancellation::default();
        let mut completion = BufferedCompletion::new(cancellation.clone());
        completion.push(GenerationEvent::Content("x".repeat(MAX_OUTPUT_BYTES)));
        completion.push(GenerationEvent::Content("x".to_owned()));
        assert!(cancellation.is_cancelled());
        assert_eq!(
            completion.into_response(Ok(())).status(),
            StatusCode::BAD_GATEWAY
        );
    }

    #[test]
    fn buffered_completion_requires_nonempty_output() {
        let cancellation = GenerationCancellation::default();
        let mut completion = BufferedCompletion::new(cancellation);
        completion.push(GenerationEvent::Complete);
        assert_eq!(
            completion.into_response(Ok(())).status(),
            StatusCode::BAD_GATEWAY
        );
    }

    #[test]
    fn buffered_completion_accepts_completed_response() {
        let cancellation = GenerationCancellation::default();
        let mut completion = BufferedCompletion::new(cancellation);
        completion.push(GenerationEvent::Content("text".to_owned()));
        completion.push(GenerationEvent::Complete);
        assert_eq!(completion.into_response(Ok(())).status(), StatusCode::OK);
    }

    #[test]
    fn dropping_response_guard_cancels_generation() {
        let cancellation = GenerationCancellation::default();
        {
            let _guard = CancelOnDrop(cancellation.clone());
        }
        assert!(cancellation.is_cancelled());
    }
}
