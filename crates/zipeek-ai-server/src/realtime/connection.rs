use axum::Error as AxumError;
use fmt::Display;
use fmt::Formatter;
use fmt::Result as FmtResult;
use postcard::Error as PostcardError;
use std::error::Error as ErrorError;
use std::{fmt, time::Duration};
use zipeek_ai_protocol::realtime::RealtimeProtocolError;

use axum::extract::ws::{CloseFrame, Message, WebSocket, close_code};
use futures_util::{SinkExt, StreamExt};
use zipeek_ai_protocol::realtime::{ClientFrame, ServerFrame};

const SEND_TIMEOUT: Duration = Duration::from_secs(15);

#[derive(Debug)]
pub(super) enum ConnectionError {
    Transport(AxumError),
    SendTimeout,
    Encoding(PostcardError),
    InvalidFrame(RealtimeProtocolError),
    TextFrame,
}

impl Display for ConnectionError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> FmtResult {
        match self {
            Self::Transport(error) => write!(formatter, "WebSocket transport error: {error}"),
            Self::SendTimeout => formatter.write_str("WebSocket send timed out"),
            Self::Encoding(error) => {
                write!(formatter, "Cannot serialize realtime response: {error}")
            }
            Self::InvalidFrame(error) => write!(formatter, "Invalid realtime request: {error}"),
            Self::TextFrame => formatter.write_str("Text realtime frames are unsupported"),
        }
    }
}

fn parse_binary(data: &[u8]) -> Result<ClientFrame, ConnectionError> {
    ClientFrame::parse(data).map_err(ConnectionError::InvalidFrame)
}

impl ErrorError for ConnectionError {}

pub(super) struct RealtimeConnection(WebSocket);

impl RealtimeConnection {
    pub(super) fn new(socket: WebSocket) -> Self {
        Self(socket)
    }

    pub(super) async fn send_frame(&mut self, frame: &ServerFrame) -> Result<(), ConnectionError> {
        let encoded = postcard::to_allocvec(frame).map_err(ConnectionError::Encoding)?;
        let result = self.send(Message::Binary(encoded.into())).await;
        if let Err(error) = &result {
            tracing::warn!(%error, "Realtime send failed");
        }
        result
    }

    pub(super) async fn recv_frame(&mut self) -> Result<Option<ClientFrame>, ConnectionError> {
        loop {
            let message = match self.0.next().await {
                Some(Ok(message)) => message,
                Some(Err(error)) => return Err(ConnectionError::Transport(error)),
                None => return Ok(None),
            };
            match message {
                Message::Binary(bytes) => {
                    return parse_binary(&bytes).map(Some);
                }
                Message::Close(_) => return Ok(None),
                Message::Text(_) => return Err(ConnectionError::TextFrame),
                Message::Ping(_) | Message::Pong(_) => {}
            }
        }
    }

    pub(super) async fn close_invalid_frame(&mut self) -> Result<(), ConnectionError> {
        self.send(Message::Close(Some(CloseFrame {
            code: close_code::POLICY,
            reason: "invalid realtime request".into(),
        })))
        .await
    }

    async fn send(&mut self, message: Message) -> Result<(), ConnectionError> {
        tokio::time::timeout(SEND_TIMEOUT, self.0.send(message))
            .await
            .map_err(|_| ConnectionError::SendTimeout)?
            .map_err(ConnectionError::Transport)
    }
}

#[cfg(test)]
mod tests {
    use super::{ConnectionError, parse_binary};
    use zipeek_ai_protocol::realtime::ClientFrame;

    #[test]
    fn validates_incoming_binary_frames() {
        let frame = parse_binary(
            &ClientFrame::Ping {
                request_id: "valid_1".into(),
            }
            .encode()
            .unwrap(),
        )
        .unwrap();
        assert!(matches!(frame, ClientFrame::Ping { request_id } if request_id == "valid_1"));
        let error = parse_binary(
            &postcard::to_allocvec(&ClientFrame::Ping {
                request_id: "../bad".into(),
            })
            .unwrap(),
        )
        .unwrap_err();
        assert!(matches!(error, ConnectionError::InvalidFrame(_)));
    }

    #[test]
    fn transport_failures_have_distinct_descriptions() {
        assert_ne!(
            ConnectionError::SendTimeout.to_string(),
            ConnectionError::TextFrame.to_string()
        );
    }
}
