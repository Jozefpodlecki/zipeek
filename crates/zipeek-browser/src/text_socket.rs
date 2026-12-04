use std::{error::Error, fmt, rc::Rc};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextSocketError {
    InvalidEndpoint,
    NonLoopbackEndpoint,
    UnsupportedProtocol,
    ConnectionFailed,
    NotOpen,
    SendFailed,
}

impl fmt::Display for TextSocketError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::InvalidEndpoint => "Invalid Local AI endpoint",
            Self::NonLoopbackEndpoint => {
                "Local AI realtime requires a loopback endpoint without credentials"
            }
            Self::UnsupportedProtocol => "Local AI realtime requires an HTTP(S) endpoint",
            Self::ConnectionFailed => "Unable to open Local AI realtime connection",
            Self::NotOpen => "Local AI realtime connection is not open",
            Self::SendFailed => "Unable to send Local AI realtime request",
        };
        formatter.write_str(message)
    }
}

impl Error for TextSocketError {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextSocketFailure {
    UnsupportedFrame,
    Transport,
}

use js_sys::Uint8Array;
use wasm_bindgen::{JsCast, closure::Closure};
use web_sys::{BinaryType, Event, MessageEvent, Url, WebSocket};

pub enum TextSocketEvent {
    Open,
    Message(Vec<u8>),
    Closed,
    Failed(TextSocketFailure),
}

pub struct TextSocket {
    socket: WebSocket,
    _open: Closure<dyn FnMut(Event)>,
    _message: Closure<dyn FnMut(MessageEvent)>,
    _error: Closure<dyn FnMut(Event)>,
    _close: Closure<dyn FnMut(Event)>,
}

impl TextSocket {
    pub fn connect_local(
        endpoint: &str,
        events: impl Fn(TextSocketEvent) + 'static,
    ) -> Result<Self, TextSocketError> {
        let url = Url::new(endpoint).map_err(|_| TextSocketError::InvalidEndpoint)?;
        if !matches!(url.hostname().as_str(), "127.0.0.1" | "localhost" | "[::1]")
            || !url.username().is_empty()
            || !url.password().is_empty()
        {
            return Err(TextSocketError::NonLoopbackEndpoint);
        }
        match url.protocol().as_str() {
            "http:" => url.set_protocol("ws:"),
            "https:" => url.set_protocol("wss:"),
            _ => return Err(TextSocketError::UnsupportedProtocol),
        }
        url.set_pathname("/v1/realtime");
        url.set_search("");
        url.set_hash("");
        let socket = WebSocket::new(&url.href()).map_err(|_| TextSocketError::ConnectionFailed)?;
        socket.set_binary_type(BinaryType::Arraybuffer);
        let events = Rc::new(events);
        let open_events = events.clone();
        let open = Closure::new(move |_: Event| open_events(TextSocketEvent::Open));
        let message_events = events.clone();
        let message = Closure::new(move |message: MessageEvent| {
            message_events(if message.data().is_instance_of::<js_sys::ArrayBuffer>() {
                TextSocketEvent::Message(Uint8Array::new(&message.data()).to_vec())
            } else {
                TextSocketEvent::Failed(TextSocketFailure::UnsupportedFrame)
            });
        });
        let error_events = events.clone();
        let error = Closure::new(move |_: Event| {
            error_events(TextSocketEvent::Failed(TextSocketFailure::Transport))
        });
        let close = Closure::new(move |_: Event| events(TextSocketEvent::Closed));
        socket.set_onopen(Some(open.as_ref().unchecked_ref()));
        socket.set_onmessage(Some(message.as_ref().unchecked_ref()));
        socket.set_onerror(Some(error.as_ref().unchecked_ref()));
        socket.set_onclose(Some(close.as_ref().unchecked_ref()));
        Ok(Self {
            socket,
            _open: open,
            _message: message,
            _error: error,
            _close: close,
        })
    }

    pub fn send(&self, data: &[u8]) -> Result<(), TextSocketError> {
        if self.socket.ready_state() != WebSocket::OPEN {
            return Err(TextSocketError::NotOpen);
        }
        self.socket
            .send_with_u8_array(data)
            .map_err(|_| TextSocketError::SendFailed)
    }
}

impl Drop for TextSocket {
    fn drop(&mut self) {
        self.socket.set_onopen(None);
        self.socket.set_onmessage(None);
        self.socket.set_onerror(None);
        self.socket.set_onclose(None);
        let _ = self.socket.close();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn socket_failure_classes_are_distinct() {
        assert_ne!(
            TextSocketFailure::Transport,
            TextSocketFailure::UnsupportedFrame
        );
        assert_ne!(
            TextSocketError::InvalidEndpoint,
            TextSocketError::NonLoopbackEndpoint
        );
        assert_eq!(
            TextSocketError::NotOpen.to_string(),
            "Local AI realtime connection is not open"
        );
    }
}
