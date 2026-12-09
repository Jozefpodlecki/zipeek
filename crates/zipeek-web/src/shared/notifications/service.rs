use std::{
    cell::RefCell,
    fmt,
    rc::{Rc, Weak},
};
use yew::Reducible;

type Listener = dyn Fn();

#[derive(Clone, Default)]
pub struct Notifications(Rc<RefCell<Vec<Weak<Listener>>>>);

pub struct Subscription {
    _listener: Rc<Listener>,
}

impl Notifications {
    pub fn subscribe(&self, listener: impl Fn() + 'static) -> Subscription {
        let listener: Rc<Listener> = Rc::new(listener);
        let mut listeners = self.0.borrow_mut();
        listeners.retain(|listener| listener.strong_count() > 0);
        listeners.push(Rc::downgrade(&listener));
        Subscription {
            _listener: listener,
        }
    }

    pub fn publish(&self) {
        let listeners = {
            let mut listeners = self.0.borrow_mut();
            listeners.retain(|listener| listener.strong_count() > 0);
            listeners.clone()
        };
        for listener in listeners {
            if let Some(listener) = listener.upgrade() {
                listener();
            }
        }
    }
}

impl PartialEq for Notifications {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl fmt::Debug for Notifications {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Notifications")
            .finish_non_exhaustive()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpeechNotification {
    Unavailable,
}

type SpeechListener = dyn Fn(SpeechNotification);

#[derive(Clone, Default)]
pub struct SpeechNotifications(Rc<RefCell<Vec<Weak<SpeechListener>>>>);

pub struct SpeechSubscription {
    _listener: Rc<SpeechListener>,
}

impl SpeechNotifications {
    pub fn subscribe(&self, listener: impl Fn(SpeechNotification) + 'static) -> SpeechSubscription {
        let listener: Rc<SpeechListener> = Rc::new(listener);
        let mut listeners = self.0.borrow_mut();
        listeners.retain(|item| item.strong_count() > 0);
        listeners.push(Rc::downgrade(&listener));
        SpeechSubscription {
            _listener: listener,
        }
    }

    pub fn publish(&self, notification: SpeechNotification) {
        let listeners = {
            let mut listeners = self.0.borrow_mut();
            listeners.retain(|item| item.strong_count() > 0);
            listeners.clone()
        };
        for listener in listeners {
            if let Some(listener) = listener.upgrade() {
                listener(notification);
            }
        }
    }
}

impl PartialEq for SpeechNotifications {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl fmt::Debug for SpeechNotifications {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("SpeechNotifications")
            .finish_non_exhaustive()
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub struct Revision(pub u64);

impl Reducible for Revision {
    type Action = ();

    fn reduce(self: Rc<Self>, (): ()) -> Rc<Self> {
        Rc::new(Self(self.0.wrapping_add(1)))
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AppNotifications {
    pub learning: Notifications,
    pub configuration: Notifications,
    pub navigation: Notifications,
    pub word_sets: Notifications,
    pub materials: Notifications,
    pub recording: Notifications,
    pub sessions: Notifications,
    pub external_sessions: Notifications,
    pub speech: SpeechNotifications,
}
