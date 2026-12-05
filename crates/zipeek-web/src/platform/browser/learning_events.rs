use std::{cell::Cell, rc::Rc};

use gloo::events::EventListener;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{BroadcastChannel, MessageEvent, Window};

use crate::shared::notifications::{Notifications, Subscription};

const CHANNEL: &str = "zipeek-learning-changes";
const CHANGE: &str = "learning_changed";

pub struct LearningEvents {
    channel: Option<BroadcastChannel>,
    subscription: Option<Subscription>,
    message: Option<EventListener>,
    _focus: EventListener,
}

fn refresh_locally(notifications: &Notifications, receiving: &Cell<bool>) {
    let previous = receiving.replace(true);
    notifications.publish();
    receiving.set(previous);
}

impl LearningEvents {
    pub fn new(window: &Window, notifications: Notifications) -> Self {
        let receiving = Rc::new(Cell::new(false));
        let channel = match BroadcastChannel::new(CHANNEL) {
            Ok(channel) => Some(channel),
            Err(error) => {
                log::warn!("Cross-tab learning notifications unavailable: {error:?}");
                None
            }
        };
        let subscription = channel.as_ref().map(|channel| {
            let channel = channel.clone();
            let receiving = receiving.clone();
            notifications.subscribe(move || {
                if !receiving.get() {
                    if let Err(error) = channel.post_message(&JsValue::from_str(CHANGE)) {
                        log::warn!("Could not notify other tabs of learning changes: {error:?}");
                    }
                }
            })
        });
        let message = channel.as_ref().map(|channel| {
            let notifications = notifications.clone();
            let receiving = receiving.clone();
            EventListener::new(channel, "message", move |event| {
                if event
                    .dyn_ref::<MessageEvent>()
                    .and_then(|event| event.data().as_string())
                    .as_deref()
                    == Some(CHANGE)
                {
                    refresh_locally(&notifications, &receiving);
                }
            })
        });
        let focus = EventListener::new(window, "focus", move |_| {
            refresh_locally(&notifications, &receiving)
        });
        Self {
            channel,
            subscription,
            message,
            _focus: focus,
        }
    }
}

impl Drop for LearningEvents {
    fn drop(&mut self) {
        drop(self.message.take());
        drop(self.subscription.take());
        if let Some(channel) = &self.channel {
            channel.close();
        }
    }
}
