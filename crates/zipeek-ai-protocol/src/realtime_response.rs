use crate::realtime::{MAX_REALTIME_FRAME_BYTES, ServerFrame};

const MAX_TRANSLATION_BYTES: usize = 64 * 1024;

pub struct RealtimeResponse {
    request_id: String,
    started: bool,
    finished: bool,
    text: String,
}

impl RealtimeResponse {
    pub fn new(request_id: String) -> Self {
        Self {
            request_id,
            started: false,
            finished: false,
            text: String::new(),
        }
    }

    pub fn accept(&mut self, raw: &str) -> Result<Option<String>, String> {
        if self.finished {
            return Err("Local AI sent a frame after completion".into());
        }
        let result = self.receive(raw);
        if result.is_err() || result.as_ref().is_ok_and(Option::is_some) {
            self.finished = true;
        }
        result
    }

    fn receive(&mut self, raw: &str) -> Result<Option<String>, String> {
        if raw.len() > MAX_REALTIME_FRAME_BYTES {
            return Err("Local AI realtime frame exceeds the size limit".into());
        }
        let frame: ServerFrame =
            serde_json::from_str(raw).map_err(|_| "Invalid Local AI realtime response")?;
        let id = match &frame {
            ServerFrame::Started { request_id }
            | ServerFrame::Delta { request_id, .. }
            | ServerFrame::Completed { request_id }
            | ServerFrame::Cancelled { request_id }
            | ServerFrame::Failed { request_id, .. }
            | ServerFrame::Pong { request_id } => request_id,
        };
        if id != &self.request_id {
            return Err("Local AI realtime response has a different request identifier".into());
        }
        match frame {
            ServerFrame::Started { .. } if !self.started => {
                self.started = true;
                Ok(None)
            }
            ServerFrame::Delta { text, .. } if self.started => {
                if self.text.len().saturating_add(text.len()) > MAX_TRANSLATION_BYTES {
                    return Err("Local AI translation exceeds the size limit".into());
                }
                self.text.push_str(&text);
                Ok(None)
            }
            ServerFrame::Completed { .. } if self.started && !self.text.trim().is_empty() => {
                Ok(Some(std::mem::take(&mut self.text)))
            }
            ServerFrame::Failed { message, .. } => {
                Err(format!("Local AI generation failed: {message}"))
            }
            ServerFrame::Cancelled { .. } => Err("Local AI generation was cancelled".into()),
            _ => Err("Invalid Local AI realtime response sequence".into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::RealtimeResponse;
    use crate::realtime::ServerFrame;

    fn send(response: &mut RealtimeResponse, frame: ServerFrame) -> Result<Option<String>, String> {
        response.accept(&serde_json::to_string(&frame).unwrap())
    }

    fn started() -> RealtimeResponse {
        let mut response = RealtimeResponse::new("translation".into());
        send(
            &mut response,
            ServerFrame::Started {
                request_id: "translation".into(),
            },
        )
        .unwrap();
        response
    }

    #[test]
    fn buffers_utf8_until_explicit_completion() {
        let mut response = started();
        for text in ["{\"chinese\":\"你好", "\",\"english\":\"Hello there.\"}"] {
            assert_eq!(
                send(
                    &mut response,
                    ServerFrame::Delta {
                        request_id: "translation".into(),
                        text: text.into(),
                    }
                ),
                Ok(None)
            );
        }
        assert_eq!(
            send(
                &mut response,
                ServerFrame::Completed {
                    request_id: "translation".into()
                }
            ),
            Ok(Some(
                "{\"chinese\":\"你好\",\"english\":\"Hello there.\"}".into()
            ))
        );
        assert!(response.accept("{}").is_err());
    }

    #[test]
    fn rejects_unstarted_empty_mismatched_and_duplicate_frames() {
        let mut unstarted = RealtimeResponse::new("translation".into());
        assert!(
            send(
                &mut unstarted,
                ServerFrame::Completed {
                    request_id: "translation".into()
                }
            )
            .is_err()
        );
        assert!(
            send(
                &mut started(),
                ServerFrame::Completed {
                    request_id: "translation".into()
                }
            )
            .is_err()
        );
        assert!(
            send(
                &mut started(),
                ServerFrame::Delta {
                    request_id: "other".into(),
                    text: "answer".into()
                }
            )
            .is_err()
        );
        assert!(
            send(
                &mut started(),
                ServerFrame::Started {
                    request_id: "translation".into()
                }
            )
            .is_err()
        );
    }

    #[test]
    fn rejects_oversized_malformed_failed_and_cancelled_output() {
        assert!(started().accept(&"x".repeat(16 * 1024 + 1)).is_err());
        assert!(started().accept("{malformed").is_err());
        assert!(
            started()
                .accept(r#"{"type":"completed","request_id":"translation","extra":true}"#)
                .is_err()
        );
        assert!(
            send(
                &mut started(),
                ServerFrame::Failed {
                    request_id: "translation".into(),
                    message: "busy".into()
                }
            )
            .unwrap_err()
            .contains("busy")
        );
        assert!(
            send(
                &mut started(),
                ServerFrame::Cancelled {
                    request_id: "translation".into()
                }
            )
            .is_err()
        );
        let mut response = started();
        let frame = ServerFrame::Delta {
            request_id: "translation".into(),
            text: "x".repeat(8000),
        };
        for _ in 0..8 {
            send(&mut response, frame.clone()).unwrap();
        }
        assert!(send(&mut response, frame).is_err());
    }
}
