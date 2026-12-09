use std::{cell::RefCell, rc::Rc};
use uuid::Uuid;

use futures::{
    channel::oneshot,
    future::{Either, select},
};
use gloo::timers::callback::Timeout;
use zipeek_ai_protocol::{
    realtime::{
        ClientFrame, RealtimeFormat, RealtimeGenerationRequest, RealtimeMessage,
        RealtimeReasoningMode,
    },
    realtime_response::RealtimeResponse,
};
use zipeek_browser::text_socket::{TextSocket, TextSocketEvent, TextSocketFailure};

use super::{AiRuntime, TranslationTask};

struct RealtimeRequest {
    socket: TextSocket,
    request_id: String,
    completed: bool,
}

impl Drop for RealtimeRequest {
    fn drop(&mut self) {
        if self.completed {
            return;
        }
        if let Ok(frame) = (ClientFrame::Cancel {
            request_id: self.request_id.clone(),
        })
        .encode()
        {
            let _ = self.socket.send(&frame);
        }
    }
}

impl AiRuntime {
    pub async fn complete_realtime_translation(
        &self,
        endpoint: &str,
        messages: Vec<serde_json::Value>,
        task: TranslationTask,
    ) -> Result<String, String> {
        let messages = messages
            .into_iter()
            .map(serde_json::from_value::<RealtimeMessage>)
            .collect::<Result<Vec<_>, _>>()
            .map_err(|_| "Invalid Local AI translation messages")?;
        let request_id = Uuid::now_v7().to_string();
        let request = RealtimeGenerationRequest {
            messages,
            format: match task {
                TranslationTask::SentencePair => RealtimeFormat::SentencePair,
                TranslationTask::Evaluation => RealtimeFormat::TranslationEvaluation,
            },
            max_output_tokens: Some(512),
            temperature: Some(0.2),
            reasoning: RealtimeReasoningMode::Auto,
        };
        let start = ClientFrame::Start {
            request_id: request_id.clone(),
            request,
        }
        .encode()
        .map_err(|error| error.to_string())?;
        let (opened, open_result) = oneshot::channel();
        let (finished, result) = oneshot::channel();
        let opened = Rc::new(RefCell::new(Some(opened)));
        let finished = Rc::new(RefCell::new(Some(finished)));
        let response = Rc::new(RefCell::new(RealtimeResponse::new(request_id.clone())));
        let socket = TextSocket::connect_local(endpoint, move |event| {
            if finished.borrow().is_none() {
                return;
            }
            let outcome = match event {
                TextSocketEvent::Open => {
                    if let Some(sender) = opened.borrow_mut().take() {
                        let _ = sender.send(());
                    }
                    None
                }
                TextSocketEvent::Message(raw) => match response.borrow_mut().accept(&raw) {
                    Ok(Some(text)) => Some(Ok(text)),
                    Ok(None) => None,
                    Err(error) => Some(Err(error.to_string())),
                },
                TextSocketEvent::Closed => Some(Err(
                    "Local AI realtime connection closed before completion".into(),
                )),
                TextSocketEvent::Failed(TextSocketFailure::UnsupportedFrame) => {
                    Some(Err("Local AI realtime received an unsupported frame".into()))
                }
                TextSocketEvent::Failed(TextSocketFailure::Transport) => Some(Err(
                    "Local AI realtime connection failed. Start Local AI in Settings and retry"
                        .into(),
                )),
            };
            if let Some(outcome) = outcome {
                opened.borrow_mut().take();
                if let Some(sender) = finished.borrow_mut().take() {
                    let _ = sender.send(outcome);
                }
            }
        })
        .map_err(|error| error.to_string())?;
        let mut active = RealtimeRequest {
            socket,
            request_id,
            completed: false,
        };
        let operation = async {
            open_result
                .await
                .map_err(|_| "Local AI realtime connection failed".to_owned())?;
            active
                .socket
                .send(&start)
                .map_err(|error| error.to_string())?;
            result
                .await
                .map_err(|_| "Local AI realtime response was interrupted".to_owned())?
        };
        let (expired, timeout) = oneshot::channel();
        let _timer = Timeout::new(120_000, move || {
            let _ = expired.send(());
        });
        let result = match select(Box::pin(operation), timeout).await {
            Either::Left((result, _)) => result,
            Either::Right(_) => Err("Local AI translation timed out. Retry the exercise".into()),
        };
        active.completed = result.is_ok();
        result
    }
}
