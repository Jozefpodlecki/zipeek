use std::rc::Rc;

use wasm_bindgen::{JsCast, closure::Closure};
use web_sys::{Event, MessageEvent, Url, WebSocket};

pub enum TextSocketEvent {
    Open,
    Message(String),
    Closed,
    Failed,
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
    ) -> Result<Self, String> {
        let url = Url::new(endpoint).map_err(|_| "Invalid Local AI endpoint")?;
        if !matches!(url.hostname().as_str(), "127.0.0.1" | "localhost" | "[::1]")
            || !url.username().is_empty()
            || !url.password().is_empty()
        {
            return Err(
                "Local AI realtime requires a loopback endpoint without credentials".into(),
            );
        }
        match url.protocol().as_str() {
            "http:" => url.set_protocol("ws:"),
            "https:" => url.set_protocol("wss:"),
            _ => return Err("Local AI realtime requires an HTTP(S) endpoint".into()),
        }
        url.set_pathname("/v1/realtime");
        url.set_search("");
        url.set_hash("");
        let socket = WebSocket::new(&url.href())
            .map_err(|_| "Unable to open Local AI realtime connection")?;
        let events = Rc::new(events);
        let open_events = events.clone();
        let open = Closure::new(move |_: Event| open_events(TextSocketEvent::Open));
        let message_events = events.clone();
        let message = Closure::new(move |message: MessageEvent| {
            message_events(match message.data().as_string() {
                Some(text) => TextSocketEvent::Message(text),
                None => TextSocketEvent::Failed,
            });
        });
        let error_events = events.clone();
        let error = Closure::new(move |_: Event| error_events(TextSocketEvent::Failed));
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

    pub fn send(&self, text: &str) -> Result<(), String> {
        if self.socket.ready_state() != WebSocket::OPEN {
            return Err("Local AI realtime connection is not open".into());
        }
        self.socket
            .send_with_str(text)
            .map_err(|_| "Unable to send Local AI realtime request".into())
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
