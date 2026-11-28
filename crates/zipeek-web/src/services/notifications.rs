use std::{
    cell::RefCell,
    fmt,
    rc::{Rc, Weak},
};

type Listener = dyn Fn();

#[derive(Clone, Default)]
pub(crate) struct Notifications(Rc<RefCell<Vec<Weak<Listener>>>>);

pub(crate) struct Subscription {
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

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Revision(pub u64);

impl yew::Reducible for Revision {
    type Action = ();

    fn reduce(self: Rc<Self>, (): ()) -> Rc<Self> {
        Rc::new(Self(self.0.wrapping_add(1)))
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct AppNotifications {
    pub configuration: Notifications,
    pub recording: Notifications,
    pub sessions: Notifications,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn delivery_stops_when_subscription_is_dropped() {
        let notifications = Notifications::default();
        let calls = Rc::new(Cell::new(0));
        let count = calls.clone();
        let subscription = notifications.subscribe(move || count.set(count.get() + 1));
        notifications.publish();
        drop(subscription);
        notifications.publish();
        assert_eq!(calls.get(), 1);
    }

    #[test]
    fn callbacks_can_subscribe_during_delivery() {
        let notifications = Notifications::default();
        let nested = notifications.clone();
        let subscription = notifications.subscribe(move || {
            let temporary = nested.subscribe(|| {});
            drop(temporary);
        });
        notifications.publish();
        drop(subscription);
    }

    #[test]
    fn application_channels_are_independent_and_clones_share_delivery() {
        let notifications = AppNotifications::default();
        let calls = Rc::new(Cell::new(0));
        let count = calls.clone();
        let subscription = notifications
            .sessions
            .subscribe(move || count.set(count.get() + 1));
        notifications.recording.publish();
        notifications.configuration.publish();
        notifications.clone().sessions.publish();
        assert_eq!(calls.get(), 1);
        drop(subscription);
    }

    #[test]
    fn revision_actions_use_current_state_for_repeated_notifications() {
        use yew::Reducible;
        let revision = Rc::new(Revision::default()).reduce(()).reduce(());
        assert_eq!(revision.0, 2);
        assert_eq!(Rc::new(Revision(u64::MAX)).reduce(()).0, 0);
    }
}
