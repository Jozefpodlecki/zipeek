use gloo::events::EventListener;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{BroadcastChannel, MessageEvent};

#[derive(Clone)]
pub struct TextBroadcastSender(BroadcastChannel);

impl TextBroadcastSender {
    pub fn send(&self, text: &str) -> Result<(), JsValue> {
        self.0.post_message(&JsValue::from_str(text))
    }
}

pub struct TextBroadcast {
    channel: BroadcastChannel,
    message: Option<EventListener>,
}

impl TextBroadcast {
    pub fn connect(name: &str, on_message: impl Fn(&str) + 'static) -> Result<Self, JsValue> {
        Self::connect_with_sender(name, move |text, _| on_message(text))
    }

    pub fn connect_with_sender(
        name: &str,
        on_message: impl Fn(&str, &TextBroadcastSender) + 'static,
    ) -> Result<Self, JsValue> {
        let channel = BroadcastChannel::new(name)?;
        let sender = TextBroadcastSender(channel.clone());
        let message = EventListener::new(&channel, "message", move |event| {
            if let Some(text) = event
                .dyn_ref::<MessageEvent>()
                .and_then(|event| event.data().as_string())
            {
                on_message(&text, &sender);
            }
        });
        Ok(Self {
            channel,
            message: Some(message),
        })
    }

    pub fn disconnect_listener(&mut self) {
        drop(self.message.take());
    }

    pub fn sender(&self) -> TextBroadcastSender {
        TextBroadcastSender(self.channel.clone())
    }
}

impl Drop for TextBroadcast {
    fn drop(&mut self) {
        self.disconnect_listener();
        self.channel.close();
    }
}
