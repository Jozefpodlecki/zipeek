use std::{cell::Cell, rc::Rc};

use gloo::events::EventListener;
use web_sys::Window;
use zipeek_application::notifications::{Notifications, Subscription};
use zipeek_browser::events::TextBroadcast;

const CHANNEL: &str = "zipeek-learning-changes";
const CHANGE: &str = "learning_changed";

pub struct LearningEvents {
    _subscription: Option<Subscription>,
    _channel: Option<TextBroadcast>,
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
        let inbound = notifications.clone();
        let inbound_guard = receiving.clone();
        let channel = match TextBroadcast::connect(CHANNEL, move |message| {
            if message == CHANGE {
                refresh_locally(&inbound, &inbound_guard);
            }
        }) {
            Ok(channel) => Some(channel),
            Err(error) => {
                log::warn!("Cross-tab learning notifications unavailable: {error:?}");
                None
            }
        };
        let subscription = channel.as_ref().map(|channel| {
            let sender = channel.sender();
            let receiving = receiving.clone();
            notifications.subscribe(move || {
                if !receiving.get() {
                    if let Err(error) = sender.send(CHANGE) {
                        log::warn!("Could not notify other tabs of learning changes: {error:?}");
                    }
                }
            })
        });
        let focus = EventListener::new(window, "focus", move |_| {
            refresh_locally(&notifications, &receiving)
        });
        Self {
            _subscription: subscription,
            _channel: channel,
            _focus: focus,
        }
    }
}
