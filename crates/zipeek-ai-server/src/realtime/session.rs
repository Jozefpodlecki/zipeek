use std::time::Duration;

use axum::extract::ws::{Message, WebSocket};
use futures_util::{SinkExt, StreamExt};
use tokio::sync::mpsc;
use zipeek_ai_core::GenerationCancellation;
use zipeek_ai_protocol::realtime::{ClientFrame, ServerFrame};

use crate::AiServer;

use super::generation::{spawn_generation, WorkerEvent};

pub(super) const MAX_PENDING_EVENTS: usize = 32;
const MAX_IDLE: Duration = Duration::from_secs(120);
const SEND_TIMEOUT: Duration = Duration::from_secs(15);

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

async fn send_frame(socket: &mut WebSocket, frame: ServerFrame) -> bool {
    let Ok(encoded) = serde_json::to_string(&frame) else {
        return false;
    };
    tokio::time::timeout(SEND_TIMEOUT, socket.send(Message::Text(encoded.into())))
        .await
        .is_ok_and(|result| result.is_ok())
}

pub(super) async fn session(mut socket: WebSocket, server: AiServer) {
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
                                message: error.to_string(),
                            }
                        } else if !completed {
                            ServerFrame::Failed {
                                request_id: id,
                                message: "model finished without a completion marker".into(),
                            }
                        } else if !has_content {
                            ServerFrame::Failed {
                                request_id: id,
                                message: "model returned an empty response".into(),
                            }
                        } else {
                            ServerFrame::Completed { request_id: id }
                        }
                    }
                };
                if !send_frame(&mut socket, frame).await {
                    break;
                }
            }
            message = socket.next() => {
                let Some(Ok(message)) = message else {
                    break;
                };
                let text = match message {
                    Message::Text(text) => text,
                    Message::Close(_) | Message::Binary(_) => break,
                    _ => continue,
                };
                let Ok(frame) = ClientFrame::parse(&text) else {
                    break;
                };
                match frame {
                    ClientFrame::Ping { request_id } => {
                        if !send_frame(&mut socket, ServerFrame::Pong { request_id }).await {
                            break;
                        }
                    }
                    ClientFrame::Cancel { request_id } => {
                        if let Some(current) = active.0.as_mut() {
                            if current.id == request_id {
                                current.user_cancelled = true;
                                current.cancellation.cancel();
                            } else if !send_frame(
                                &mut socket,
                                ServerFrame::Failed {
                                    request_id,
                                    message: "request is not active".into(),
                                },
                            )
                            .await
                            {
                                break;
                            }
                        } else if !send_frame(
                                &mut socket,
                                ServerFrame::Failed {
                                    request_id,
                                    message: "request is not active".into(),
                                },
                            )
                            .await
                            {
                                break;
                            }
                    }
                    ClientFrame::Start { request_id, request } => {
                        if active.0.is_some() {
                            if !send_frame(
                                &mut socket,
                                ServerFrame::Failed {
                                    request_id,
                                    message: "connection already has an active request".into(),
                                },
                            )
                            .await
                            {
                                break;
                            }
                            continue;
                        }
                        let Ok(permit) = server.slots.clone().try_acquire_owned() else {
                            if !send_frame(
                                &mut socket,
                                ServerFrame::Failed {
                                    request_id,
                                    message: "model is busy".into(),
                                },
                            )
                            .await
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
                        if !send_frame(
                            &mut socket,
                            ServerFrame::Started {
                                request_id: request_id.clone(),
                            },
                        )
                        .await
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
