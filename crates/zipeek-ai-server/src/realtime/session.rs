use std::time::Duration;
use zipeek_ai_protocol::failure::{AiFailure, AiFailureClass};

use axum::extract::ws::WebSocket;
use tokio::sync::mpsc;
use zipeek_ai_core::{GenerationCancellation, GenerationError};
use zipeek_ai_protocol::realtime::{ClientFrame, ServerFrame};

use crate::AiServer;

use super::{
    connection::{ConnectionError, RealtimeConnection},
    generation::{WorkerEvent, spawn_generation},
};

pub(super) const MAX_PENDING_EVENTS: usize = 32;
const MAX_IDLE: Duration = Duration::from_secs(120);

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

pub(super) async fn session(socket: WebSocket, server: AiServer) {
    let mut connection = RealtimeConnection::new(socket);
    let (sender, mut receiver) = mpsc::channel::<WorkerEvent>(MAX_PENDING_EVENTS);
    let mut active = CancelOnDrop(None);
    loop {
        tokio::select! {
            _ = tokio::time::sleep(MAX_IDLE), if active.0.is_none() => break,
            event = receiver.recv(), if active.0.is_some() => {
                let Some(event) = event else {
                    break;
                };
                let frame = match event {
                    WorkerEvent::Content { id, text } => {
                        if active.0.as_ref().is_none_or(|current| {
                            current.id != id || current.cancellation.is_cancelled()
                        }) {
                            continue;
                        }
                        ServerFrame::Delta { request_id: id, text }
                    }
                    WorkerEvent::Reasoning { id, text } => {
                        if active.0.as_ref().is_none_or(|current| {
                            current.id != id || current.cancellation.is_cancelled()
                        }) {
                            continue;
                        }
                        ServerFrame::ReasoningDelta { request_id: id, text }
                    }
                    WorkerEvent::Finished { id, result, completed, has_content } => {
                        if active.0.as_ref().is_none_or(|current| current.id != id) {
                            continue;
                        }
                        let cancelled = active
                            .0
                            .as_ref()
                            .is_some_and(|current| current.user_cancelled);
                        active.0 = None;
                        if cancelled {
                            ServerFrame::Cancelled { request_id: id }
                        } else if let Err(error) = result {
                            ServerFrame::Failed {
                                request_id: id,
                                failure: generation_failure(error),
                            }
                        } else if !completed {
                            ServerFrame::Failed {
                                request_id: id,
                                failure: AiFailure::new(AiFailureClass::InvalidResponse, "model finished without a completion marker"),
                            }
                        } else if !has_content {
                            ServerFrame::Failed {
                                request_id: id,
                                failure: AiFailure::new(AiFailureClass::EmptyCompletion, "model returned an empty response"),
                            }
                        } else {
                            ServerFrame::Completed { request_id: id }
                        }
                    }
                };
                if connection.send_frame(&frame).await.is_err() {
                    break;
                }
            }
            message = connection.recv_frame() => {
                let frame = match message {
                    Ok(Some(frame)) => frame,
                    Ok(None) => break,
                    Err(error) => {
                        tracing::warn!(%error, "Realtime receive failed");
                        if matches!(
                            error,
                            ConnectionError::InvalidFrame(_) | ConnectionError::TextFrame
                        ) && let Err(close_error) = connection.close_invalid_frame().await {
                            tracing::warn!(%close_error, "Realtime close failed");
                        }
                        break;
                    }
                };
                match frame {
                    ClientFrame::Ping { request_id } => {
                        if connection.send_frame(&ServerFrame::Pong { request_id }).await.is_err() {
                            break;
                        }
                    }
                    ClientFrame::Cancel { request_id } => {
                        let matching = active
                            .0
                            .as_ref()
                            .is_some_and(|current| current.id == request_id);
                        if matching {
                            if let Some(current) = active.0.as_mut() {
                                current.user_cancelled = true;
                                current.cancellation.cancel();
                            }
                        } else if connection
                            .send_frame(&ServerFrame::Failed {
                                request_id,
                                failure: AiFailure::new(AiFailureClass::RequestRejected, "request is not active"),
                            })
                            .await
                            .is_err()
                        {
                            break;
                        }
                    }
                    ClientFrame::Start { request_id, request } => {
                        if active.0.is_some() {
                            if connection
                                .send_frame(&ServerFrame::Failed {
                                    request_id,
                                    failure: AiFailure::new(AiFailureClass::Busy, "connection already has an active request"),
                                })
                                .await
                                .is_err()
                            {
                                break;
                            }
                            continue;
                        }
                        let Ok(permit) = server.slots.clone().try_acquire_owned() else {
                            if connection
                                .send_frame(&ServerFrame::Failed {
                                    request_id,
                                    failure: AiFailure::new(AiFailureClass::Busy, "model is busy"),
                                })
                                .await
                                .is_err()
                            {
                                break;
                            }
                            continue;
                        };
                        let cancellation = GenerationCancellation::default();
                        active.0 = Some(ActiveRequest {
                            id: request_id.clone(),
                            cancellation: cancellation.clone(),
                            user_cancelled: false,
                        });
                        if connection
                            .send_frame(&ServerFrame::Started {
                                request_id: request_id.clone(),
                            })
                            .await
                            .is_err()
                        {
                            break;
                        }
                        let backend = server.backend.clone();
                        let model = server.model.clone();
                        let sender = sender.clone();
                        spawn_generation(
                            backend,
                            model,
                            sender,
                            request_id,
                            request,
                            cancellation,
                            permit,
                        );
                    }
                }
            }
        }
    }
}

fn generation_failure(error: GenerationError) -> AiFailure {
    let class = match &error {
        GenerationError::InvalidRequest(_) | GenerationError::UnsupportedCapability(_) => {
            AiFailureClass::RequestRejected
        }
        GenerationError::ModelUnavailable(_) => AiFailureClass::Unavailable,
        GenerationError::Cancelled => AiFailureClass::Cancelled,
        GenerationError::Backend(_) => AiFailureClass::Transient,
    };
    AiFailure::new(class, error.to_string())
}
