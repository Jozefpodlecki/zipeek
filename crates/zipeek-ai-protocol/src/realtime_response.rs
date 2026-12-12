use crate::failure::{AiFailure, AiFailureClass};
use crate::realtime::{MAX_REALTIME_FRAME_BYTES, ServerFrame};
use postcard::Error as PostcardError;
use std::mem;
use std::{
    error::Error,
    fmt::{Display, Formatter, Result as FmtResult},
};

const MAX_TRANSLATION_BYTES: usize = 64 * 1024;

#[derive(Debug)]
pub enum RealtimeResponseError {
    FrameTooLarge,
    Decode(PostcardError),
    RequestIdMismatch,
    InvalidSequence,
    AlreadyFinished,
    OutputTooLarge,
    EmptyOutput,
    GenerationFailed { failure: AiFailure },
    Cancelled,
}

impl Display for RealtimeResponseError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> FmtResult {
        match self {
            Self::FrameTooLarge => {
                formatter.write_str("Local AI realtime frame exceeds the size limit")
            }
            Self::Decode(_) => formatter.write_str("Invalid Local AI realtime response"),
            Self::RequestIdMismatch => {
                formatter.write_str("Local AI realtime response has a different request identifier")
            }
            Self::InvalidSequence => {
                formatter.write_str("Invalid Local AI realtime response sequence")
            }
            Self::AlreadyFinished => formatter.write_str("Local AI sent a frame after completion"),
            Self::OutputTooLarge => {
                formatter.write_str("Local AI translation exceeds the size limit")
            }
            Self::EmptyOutput => {
                formatter.write_str("Local AI generation completed without an answer")
            }
            Self::GenerationFailed { failure } => {
                write!(formatter, "Local AI generation failed: {failure}")
            }
            Self::Cancelled => formatter.write_str("Local AI generation was cancelled"),
        }
    }
}

impl Error for RealtimeResponseError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Decode(error) => Some(error),
            _ => None,
        }
    }
}

impl RealtimeResponseError {
    pub fn failure(&self) -> AiFailure {
        let class = match self {
            Self::GenerationFailed { failure } => return failure.clone(),
            Self::Cancelled => AiFailureClass::Cancelled,
            Self::EmptyOutput => AiFailureClass::EmptyCompletion,
            Self::OutputTooLarge => AiFailureClass::OutputLimit,
            _ => AiFailureClass::InvalidResponse,
        };
        AiFailure::new(class, self.to_string())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ResponseState {
    AwaitingStart,
    Streaming,
    Finished,
}

pub struct RealtimeResponse {
    request_id: String,
    state: ResponseState,
    text: String,
}

impl RealtimeResponse {
    pub fn new(request_id: String) -> Self {
        Self {
            request_id,
            state: ResponseState::AwaitingStart,
            text: String::new(),
        }
    }

    pub fn accept(&mut self, raw: &[u8]) -> Result<Option<String>, RealtimeResponseError> {
        if self.state == ResponseState::Finished {
            return Err(RealtimeResponseError::AlreadyFinished);
        }
        let result = self.receive(raw);
        if result.is_err() || result.as_ref().is_ok_and(Option::is_some) {
            self.state = ResponseState::Finished;
        }
        result
    }

    fn receive(&mut self, raw: &[u8]) -> Result<Option<String>, RealtimeResponseError> {
        if raw.len() > MAX_REALTIME_FRAME_BYTES {
            return Err(RealtimeResponseError::FrameTooLarge);
        }
        let frame: ServerFrame =
            postcard::from_bytes(raw).map_err(RealtimeResponseError::Decode)?;
        let id = match &frame {
            ServerFrame::Started { request_id }
            | ServerFrame::Delta { request_id, .. }
            | ServerFrame::ReasoningDelta { request_id, .. }
            | ServerFrame::Completed { request_id }
            | ServerFrame::Cancelled { request_id }
            | ServerFrame::Failed { request_id, .. }
            | ServerFrame::Pong { request_id } => request_id,
        };
        if id != &self.request_id {
            return Err(RealtimeResponseError::RequestIdMismatch);
        }
        match frame {
            ServerFrame::Started { .. } if self.state == ResponseState::AwaitingStart => {
                self.state = ResponseState::Streaming;
                Ok(None)
            }
            ServerFrame::ReasoningDelta { .. } if self.state == ResponseState::Streaming => {
                Ok(None)
            }
            ServerFrame::Delta { text, .. } if self.state == ResponseState::Streaming => {
                if self.text.len().saturating_add(text.len()) > MAX_TRANSLATION_BYTES {
                    return Err(RealtimeResponseError::OutputTooLarge);
                }
                self.text.push_str(&text);
                Ok(None)
            }
            ServerFrame::Completed { .. }
                if self.state == ResponseState::Streaming && !self.text.trim().is_empty() =>
            {
                Ok(Some(mem::take(&mut self.text)))
            }
            ServerFrame::Failed { failure, .. } => {
                Err(RealtimeResponseError::GenerationFailed { failure })
            }
            ServerFrame::Cancelled { .. } => Err(RealtimeResponseError::Cancelled),
            ServerFrame::Completed { .. } if self.state == ResponseState::Streaming => {
                Err(RealtimeResponseError::EmptyOutput)
            }
            _ => Err(RealtimeResponseError::InvalidSequence),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{RealtimeResponse, RealtimeResponseError};
    use crate::failure::{AiFailure, AiFailureClass};
    use crate::realtime::ServerFrame;

    fn send(
        response: &mut RealtimeResponse,
        frame: ServerFrame,
    ) -> Result<Option<String>, RealtimeResponseError> {
        response.accept(&postcard::to_allocvec(&frame).unwrap())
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
    fn reasoning_does_not_contaminate_final_answer() {
        let mut response = started();
        assert_eq!(
            send(
                &mut response,
                ServerFrame::ReasoningDelta {
                    request_id: "translation".into(),
                    text: "working through the request".into(),
                }
            )
            .unwrap(),
            None
        );
        assert_eq!(
            send(
                &mut response,
                ServerFrame::Delta {
                    request_id: "translation".into(),
                    text: "你好".into(),
                }
            )
            .unwrap(),
            None
        );
        assert_eq!(
            send(
                &mut response,
                ServerFrame::Completed {
                    request_id: "translation".into(),
                }
            )
            .unwrap(),
            Some("你好".into())
        );
    }

    #[test]
    fn reasoning_only_cannot_complete() {
        let mut response = started();
        assert_eq!(
            send(
                &mut response,
                ServerFrame::ReasoningDelta {
                    request_id: "translation".into(),
                    text: "reasoning".into(),
                }
            )
            .unwrap(),
            None
        );
        assert!(
            send(
                &mut response,
                ServerFrame::Completed {
                    request_id: "translation".into(),
                }
            )
            .is_err()
        );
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
                )
                .unwrap(),
                None
            );
        }
        assert_eq!(
            send(
                &mut response,
                ServerFrame::Completed {
                    request_id: "translation".into()
                }
            )
            .unwrap(),
            Some("{\"chinese\":\"你好\",\"english\":\"Hello there.\"}".into())
        );
        assert!(response.accept(&[255, 255]).is_err());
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
        assert!(started().accept(&vec![0; 16 * 1024 + 1]).is_err());
        assert!(started().accept(&[255, 255, 255]).is_err());
        assert!(started().accept(&[254, 254]).is_err());
        assert!(
            send(
                &mut started(),
                ServerFrame::Failed {
                    request_id: "translation".into(),
                    failure: AiFailure::new(AiFailureClass::Busy, "busy")
                }
            )
            .unwrap_err()
            .to_string()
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
    #[test]
    fn response_errors_are_typed_and_terminal() {
        let mut response = started();
        assert!(matches!(
            send(
                &mut response,
                ServerFrame::Delta {
                    request_id: "other".into(),
                    text: "answer".into(),
                }
            ),
            Err(RealtimeResponseError::RequestIdMismatch)
        ));
        assert!(matches!(
            response.accept(&[255]),
            Err(RealtimeResponseError::AlreadyFinished)
        ));
    }
}
