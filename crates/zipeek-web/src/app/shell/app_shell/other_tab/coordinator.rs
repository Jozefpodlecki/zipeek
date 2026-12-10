use chrono::Utc;

use std::{cell::RefCell, rc::Rc};

use gloo::timers::callback::Interval;
use wasm_bindgen::JsValue;
use zipeek_browser::events::{TextBroadcast, TextBroadcastSender};
use yew::UseStateHandle;

use super::{identity::TabId, protocol::TabMessage, registry::PeerRegistry};

const CHANNEL: &str = "zipeek-active-tabs";
const HEARTBEAT_MS: u32 = 2_000;

fn now_ms() -> i64 {
    Utc::now().timestamp_millis()
}

fn broadcast(channel: &TextBroadcastSender, message: TabMessage) -> Result<(), JsValue> {
    channel.send(&message.encode())
}

pub struct TabCoordinator {
    channel: TextBroadcast,
    id: TabId,
    _heartbeat: Interval,
}

impl TabCoordinator {
    pub fn start(other_open: UseStateHandle<bool>) -> Result<Self, JsValue> {
        let id = TabId::new();
        let peers = Rc::new(RefCell::new(PeerRegistry::default()));
        let listener_peers = Rc::clone(&peers);
        let listener_state = other_open.clone();
        let channel = TextBroadcast::connect_with_sender(CHANNEL, move |text, sender| {
            let Some(message) = TabMessage::decode(text) else {
                return;
            };
            if message.sender() == id {
                return;
            }
            let mut peers = listener_peers.borrow_mut();
            let now = now_ms();
            peers.expire(now);
            peers.observe(message, now);
            listener_state.set(peers.has_peers());
            if matches!(message, TabMessage::Hello(_)) {
                let _ = broadcast(sender, TabMessage::Alive(id));
            }
        })?;

        let heartbeat_channel = channel.sender();
        let heartbeat_peers = peers;
        let heartbeat_state = other_open;
        let heartbeat = Interval::new(HEARTBEAT_MS, move || {
            let mut peers = heartbeat_peers.borrow_mut();
            peers.expire(now_ms());
            heartbeat_state.set(peers.has_peers());
            let _ = broadcast(&heartbeat_channel, TabMessage::Alive(id));
        });
        let _ = broadcast(&channel.sender(), TabMessage::Hello(id));
        Ok(Self {
            channel,
            id,
            _heartbeat: heartbeat,
        })
    }
}

impl Drop for TabCoordinator {
    fn drop(&mut self) {
        self.channel.disconnect_listener();
        let _ = broadcast(&self.channel.sender(), TabMessage::Goodbye(self.id));
    }
}
