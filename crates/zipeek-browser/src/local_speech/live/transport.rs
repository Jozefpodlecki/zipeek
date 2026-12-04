use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use js_sys::{Function, Promise};
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use wasm_bindgen_futures::JsFuture;
use web_sys::{Event, WebSocket};

use super::packetizer::Packetizer;
use zipeek_tts_stt_client::live_protocol::LiveClientFrame;

const MAX_BUFFERED_BYTES: f64 = 65_536.0;
pub(super) const SERVICE_URL: &str = "ws://127.0.0.1:8799/v1/stt/live";

pub(super) fn send(socket: &WebSocket, frame: &LiveClientFrame) -> Result<(), JsValue> {
    let bytes = postcard::to_allocvec(frame)
        .map_err(|_| JsValue::from_str("Could not encode live speech frame"))?;
    socket.send_with_u8_array(&bytes)
}

pub(super) fn drain(
    socket: &WebSocket,
    packetizer: &mut Packetizer,
    finish: bool,
) -> Result<(), JsValue> {
    while let Some(packet) = packetizer.take_packet(finish) {
        if f64::from(socket.buffered_amount()) > MAX_BUFFERED_BYTES {
            return Err(JsValue::from_str("Live audio transport is congested"));
        }
        send(socket, &LiveClientFrame::Audio(packet))?;
    }
    Ok(())
}

struct PendingConnection {
    socket: WebSocket,
    on_open: Closure<dyn FnMut(Event)>,
    on_failure: Closure<dyn FnMut(Event)>,
    connected: bool,
}

impl PendingConnection {
    fn new(socket: &WebSocket, resolve: Function) -> Self {
        let on_open = {
            let resolve = resolve.clone();
            Closure::<dyn FnMut(Event)>::new(move |_| {
                let _ = resolve.call0(&JsValue::UNDEFINED);
            })
        };
        let on_failure = Closure::<dyn FnMut(Event)>::new(move |_| {
            let _ = resolve.call0(&JsValue::UNDEFINED);
        });
        socket.set_onopen(Some(on_open.as_ref().unchecked_ref()));
        socket.set_onerror(Some(on_failure.as_ref().unchecked_ref()));
        socket.set_onclose(Some(on_failure.as_ref().unchecked_ref()));
        Self {
            socket: socket.clone(),
            on_open,
            on_failure,
            connected: false,
        }
    }
}

impl Drop for PendingConnection {
    fn drop(&mut self) {
        self.socket.set_onopen(None);
        self.socket.set_onerror(None);
        self.socket.set_onclose(None);
        if !self.connected {
            let _ = self.socket.close();
        }
        let _ = (&self.on_open, &self.on_failure);
    }
}

pub(super) async fn wait_for_connection(socket: &WebSocket) -> Result<(), JsValue> {
    let resolver = Rc::new(RefCell::new(None::<Function>));
    let ready = Promise::new(&mut {
        let resolver = resolver.clone();
        move |resolve, _reject| {
            *resolver.borrow_mut() = Some(resolve);
        }
    });
    let resolve = resolver
        .borrow_mut()
        .take()
        .ok_or_else(|| JsValue::from_str("Could not initialize live speech connection"))?;
    let mut pending = PendingConnection::new(socket, resolve);
    let result = JsFuture::from(ready).await;
    pending.connected = result.is_ok() && socket.ready_state() == WebSocket::OPEN;
    if pending.connected {
        Ok(())
    } else {
        Err(JsValue::from_str(
            "Could not connect to local speech service",
        ))
    }
}

// Close the socket even if a future is cancelled during microphone permission
// or worklet registration. Once established, LiveConnection owns it instead.
pub(super) struct ConnectingSocket {
    pub(super) socket: WebSocket,
    pub(super) handed_off: Cell<bool>,
}

impl Drop for ConnectingSocket {
    fn drop(&mut self) {
        if !self.handed_off.get() {
            self.socket.set_onmessage(None);
            self.socket.set_onclose(None);
            self.socket.set_onerror(None);
            let _ = self.socket.close();
        }
    }
}
