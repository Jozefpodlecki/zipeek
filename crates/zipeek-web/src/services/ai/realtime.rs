use thiserror::Error;
use wasm_bindgen::{JsCast, closure::Closure};
use web_sys::{Event, MessageEvent, Url, WebSocket};
use yew::Callback;
use zipeek_ai_protocol::realtime::{
    ClientFrame, RealtimeGenerationRequest, ServerFrame,
};

use super::AiRuntime;

#[derive(Clone, Debug, Error, PartialEq, Eq)]
pub(crate) enum RealtimeClientError {
    #[error("Invalid AI endpoint URL")]
    InvalidEndpoint,
    #[error("Realtime requires an HTTP(S) AI endpoint")]
    UnsupportedEndpointProtocol,
    #[error("Unable to open local AI realtime connection")]
    ConnectionFailed,
    #[error("Realtime response is not a text frame")]
    NonTextFrame,
    #[error("Invalid realtime response frame")]
    InvalidServerFrame,
    #[error("Realtime transport failed")]
    TransportFailed,
    #[error("Realtime connection is not open")]
    ConnectionNotOpen,
    #[error("Invalid realtime request: {0}")]
    InvalidRequest(&'static str),
    #[error("Failed to send realtime request")]
    SendFailed,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum RealtimeEvent {
    Connected,
    Frame(ServerFrame),
    Disconnected,
    Error(RealtimeClientError),
}

pub(crate) struct AiRealtimeClient {
    socket: WebSocket,
    on_open: Closure<dyn FnMut(Event)>,
    on_message: Closure<dyn FnMut(MessageEvent)>,
    on_error: Closure<dyn FnMut(Event)>,
    on_close: Closure<dyn FnMut(Event)>,
}

impl AiRealtimeClient {
    pub(crate) fn connect(
        endpoint: &str,
        events: Callback<RealtimeEvent>,
    ) -> Result<Self, RealtimeClientError> {
        let url = realtime_url(endpoint)?;
        let socket = WebSocket::new(&url).map_err(|_| RealtimeClientError::ConnectionFailed)?;

        let on_open = {
            let events = events.clone();
            Closure::<dyn FnMut(Event)>::new(move |_| events.emit(RealtimeEvent::Connected))
        };
        let on_message = {
            let events = events.clone();
            Closure::<dyn FnMut(MessageEvent)>::new(move |message: MessageEvent| {
                let result = decode_server_frame(&message);
                match result {
                    Ok(frame) => events.emit(RealtimeEvent::Frame(frame)),
                    Err(error) => events.emit(RealtimeEvent::Error(error)),
                }
            })
        };
        let on_error = {
            let events = events.clone();
            Closure::<dyn FnMut(Event)>::new(move |_| {
                events.emit(RealtimeEvent::Error(RealtimeClientError::TransportFailed));
            })
        };
        let on_close = Closure::<dyn FnMut(Event)>::new(move |_| {
            events.emit(RealtimeEvent::Disconnected);
        });

        socket.set_onopen(Some(on_open.as_ref().unchecked_ref()));
        socket.set_onmessage(Some(on_message.as_ref().unchecked_ref()));
        socket.set_onerror(Some(on_error.as_ref().unchecked_ref()));
        socket.set_onclose(Some(on_close.as_ref().unchecked_ref()));

        Ok(Self {
            socket,
            on_open,
            on_message,
            on_error,
            on_close,
        })
    }

    pub(crate) fn start(
        &self,
        request_id: String,
        request: RealtimeGenerationRequest,
    ) -> Result<(), RealtimeClientError> {
        self.send(&ClientFrame::Start { request_id, request })
    }

    pub(crate) fn cancel(&self, request_id: String) -> Result<(), RealtimeClientError> {
        self.send(&ClientFrame::Cancel { request_id })
    }

    pub(crate) fn ping(&self, request_id: String) -> Result<(), RealtimeClientError> {
        self.send(&ClientFrame::Ping { request_id })
    }

    fn send(&self, frame: &ClientFrame) -> Result<(), RealtimeClientError> {
        if self.socket.ready_state() != WebSocket::OPEN {
            return Err(RealtimeClientError::ConnectionNotOpen);
        }

        let encoded = frame.encode().map_err(RealtimeClientError::InvalidRequest)?;
        self.socket
            .send_with_str(&encoded)
            .map_err(|_| RealtimeClientError::SendFailed)
    }
}

impl Drop for AiRealtimeClient {
    fn drop(&mut self) {
        self.socket.set_onopen(None);
        self.socket.set_onmessage(None);
        self.socket.set_onerror(None);
        self.socket.set_onclose(None);
        let _ = self.socket.close();
    }
}

fn decode_server_frame(message: &MessageEvent) -> Result<ServerFrame, RealtimeClientError> {
    let raw: String = message
        .data()
        .as_string()
        .ok_or(RealtimeClientError::NonTextFrame)?;
    serde_json::from_str(&raw).map_err(|_| RealtimeClientError::InvalidServerFrame)
}

fn realtime_url(endpoint: &str) -> Result<String, RealtimeClientError> {
    let url = Url::new(endpoint).map_err(|_| RealtimeClientError::InvalidEndpoint)?;
    match url.protocol().as_str() {
        "http:" => url.set_protocol("ws:"),
        "https:" => url.set_protocol("wss:"),
        _ => return Err(RealtimeClientError::UnsupportedEndpointProtocol),
    }
    url.set_pathname("/v1/realtime");
    url.set_search("");
    url.set_hash("");
    Ok(url.href())
}

impl AiRuntime {
    pub(crate) fn connect_realtime(
        &self,
        endpoint: &str,
        events: Callback<RealtimeEvent>,
    ) -> Result<AiRealtimeClient, RealtimeClientError> {
        AiRealtimeClient::connect(endpoint, events)
    }
}
