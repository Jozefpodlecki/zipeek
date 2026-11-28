use axum::{
    extract::{
        State,
        ws::{Message, WebSocket, WebSocketUpgrade},
    },
    response::Response,
};
use futures_util::{SinkExt, StreamExt};
use std::time::Duration;
use tokio::sync::mpsc;
use zipeek_ai_core::{
    ChatMessage, ChatRole, GenerationCancellation, GenerationError, GenerationEvent,
    GenerationFormat, GenerationOptions, GenerationRequest,
};
use zipeek_ai_protocol::realtime::{ClientFrame, MAX_REALTIME_FRAME_BYTES, ServerFrame};

use crate::AiServer;

const MAX_PENDING_EVENTS: usize = 32;
const MAX_IDLE: Duration = Duration::from_secs(120);
const SEND_TIMEOUT: Duration = Duration::from_secs(15);
const MAX_DELTA_BYTES: usize = 2 * 1024;
const MAX_OUTPUT_BYTES: usize = 4 * 1024 * 1024;

struct ActiveRequest {
    id: String,
    cancellation: GenerationCancellation,
    user_cancelled: bool,
}

struct CancelOnDrop(Option<ActiveRequest>);

impl Drop for CancelOnDrop {
    fn drop(&mut self) {
        if let Some(active) = &self.0 {
            active.cancellation.cancel();
        }
    }
}

enum WorkerEvent {
    Content {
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

pub(super) async fn upgrade(
    State(state): State<AiServer>,
    websocket: WebSocketUpgrade,
) -> Response {
    websocket
        .max_message_size(MAX_REALTIME_FRAME_BYTES)
        .max_frame_size(MAX_REALTIME_FRAME_BYTES)
        .on_upgrade(move |socket| session(socket, state))
}

async fn send_frame(socket: &mut WebSocket, frame: ServerFrame) -> bool {
    let Ok(encoded) = serde_json::to_string(&frame) else {
        return false;
    };
    tokio::time::timeout(SEND_TIMEOUT, socket.send(Message::Text(encoded.into())))
        .await
        .is_ok_and(|result| result.is_ok())
}

async fn session(mut socket: WebSocket, server: AiServer) {
    let (sender, mut receiver) = mpsc::channel::<WorkerEvent>(MAX_PENDING_EVENTS);
    let mut active = CancelOnDrop(None);
    loop {
        tokio::select! {
            _ = tokio::time::sleep(MAX_IDLE), if active.0.is_none() => break,
            event = receiver.recv(), if active.0.is_some() => {
                let Some(event) = event else { break; };
                let frame = match event {
                    WorkerEvent::Content { id, text } => {
                        if active.0.as_ref().is_none_or(|current| current.id != id || current.cancellation.is_cancelled()) { continue; }
                        ServerFrame::Delta { request_id: id, text }
                    }
                    WorkerEvent::Finished { id, result, completed, has_content } => {
                        if active.0.as_ref().is_none_or(|current| current.id != id) { continue; }
                        let cancelled = active.0.as_ref().is_some_and(|current| current.user_cancelled);
                        active.0 = None;
                        if cancelled {
                            ServerFrame::Cancelled { request_id: id }
                        } else if let Err(error) = result {
                            ServerFrame::Failed { request_id: id, message: error.to_string() }
                        } else if !completed {
                            ServerFrame::Failed { request_id: id, message: "model finished without a completion marker".into() }
                        } else if !has_content {
                            ServerFrame::Failed { request_id: id, message: "model returned an empty response".into() }
                        } else {
                            ServerFrame::Completed { request_id: id }
                        }
                    }
                };
                if !send_frame(&mut socket, frame).await { break; }
            }
            message = socket.next() => {
                let Some(Ok(message)) = message else { break; };
                let text = match message {
                    Message::Text(text) => text,
                    Message::Close(_) | Message::Binary(_) => break,
                    _ => continue,
                };
                let Ok(frame) = ClientFrame::parse(&text) else { break; };
                match frame {
                    ClientFrame::Ping { request_id } => {
                        if !send_frame(&mut socket, ServerFrame::Pong { request_id }).await { break; }
                    }
                    ClientFrame::Cancel { request_id } => {
                        if let Some(current) = active.0.as_mut() {
                            if current.id == request_id {
                                current.user_cancelled = true;
                                current.cancellation.cancel();
                            } else if !send_frame(&mut socket, ServerFrame::Failed { request_id, message: "request is not active".into() }).await { break; }
                        } else if !send_frame(&mut socket, ServerFrame::Failed { request_id, message: "request is not active".into() }).await { break; }
                    }
                    ClientFrame::Start { request_id, prompt } => {
                        if active.0.is_some() {
                            if !send_frame(&mut socket, ServerFrame::Failed { request_id, message: "connection already has an active request".into() }).await { break; }
                            continue;
                        }
                        let Ok(permit) = server.slots.clone().try_acquire_owned() else {
                            if !send_frame(&mut socket, ServerFrame::Failed { request_id, message: "model is busy".into() }).await { break; }
                            continue;
                        };
                        let cancellation = GenerationCancellation::default();
                        active.0 = Some(ActiveRequest {
                            id: request_id.clone(),
                            cancellation: cancellation.clone(),
                            user_cancelled: false,
                        });
                        if !send_frame(&mut socket, ServerFrame::Started { request_id: request_id.clone() }).await { break; }
                        let backend = server.backend.clone();
                        let model = server.model.clone();
                        let sender = sender.clone();
                        tokio::spawn(async move {
                            let _permit = permit;
                            let request = GenerationRequest {
                                model,
                                messages: vec![ChatMessage { role: ChatRole::User, content: prompt }],
                                options: GenerationOptions::default(),
                                format: GenerationFormat::Text,
                            };
                            let mut completed = false;
                            let mut has_content = false;
                            let mut bytes = 0usize;
                            let mut overflow = false;
                            let mut invalid_sequence = false;
                            let result = backend.generate(request, cancellation.clone(), &mut |event| {
                                if cancellation.is_cancelled() { return; }
                                match event {
                                    GenerationEvent::Complete if completed => {
                                        invalid_sequence = true;
                                        cancellation.cancel();
                                    }
                                    GenerationEvent::Complete => completed = true,
                                    GenerationEvent::Content(_) if completed => {
                                        invalid_sequence = true;
                                        cancellation.cancel();
                                    }
                                    GenerationEvent::Content(text) => {
                                        has_content |= !text.trim().is_empty();
                                        bytes = bytes.saturating_add(text.len());
                                        if text.len() > MAX_DELTA_BYTES || bytes > MAX_OUTPUT_BYTES {
                                            overflow = true;
                                            cancellation.cancel();
                                        } else if sender.try_send(WorkerEvent::Content { id: request_id.clone(), text }).is_err() {
                                            overflow = true;
                                            cancellation.cancel();
                                        }
                                    }
                                }
                            }).await;
                            let result = if invalid_sequence {
                                Err(GenerationError::Backend("model emitted events after completion".into()))
                            } else if overflow {
                                Err(GenerationError::Backend("realtime output limit or consumer capacity exceeded".into()))
                            } else {
                                result
                            };
                            let _ = sender.send(WorkerEvent::Finished { id: request_id, result, completed, has_content }).await;
                        });
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounded_streaming_limits_are_smaller_than_protocol_frame_limit() {
        assert!(MAX_DELTA_BYTES < MAX_REALTIME_FRAME_BYTES);
        assert!(MAX_PENDING_EVENTS > 0);
        assert!(MAX_OUTPUT_BYTES >= MAX_DELTA_BYTES);
        assert!(MAX_DELTA_BYTES * 6 + 512 < MAX_REALTIME_FRAME_BYTES);
    }
}
