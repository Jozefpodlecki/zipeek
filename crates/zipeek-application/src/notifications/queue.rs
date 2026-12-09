use std::rc::Rc;

use super::{Notification, NotificationId, NotificationKind, NotificationLifetime};

const QUEUE_LIMIT: usize = 24;
pub const VISIBLE_LIMIT: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Entering,
    Visible,
    Exiting,
}

#[derive(Clone, PartialEq)]
pub struct Entry {
    pub id: NotificationId,
    pub notification: Notification,
    pub phase: Phase,
}

#[derive(Clone, Default, PartialEq)]
pub struct NotificationState {
    sequence: u64,
    pub entries: Vec<Entry>,
}

pub enum Action {
    Publish(Notification),
    Show(NotificationId),
    Dismiss(NotificationId),
    Remove(NotificationId),
}

impl NotificationState {
    pub fn transition(self: Rc<Self>, action: Action) -> Rc<Self> {
        let mut next = (*self).clone();
        match action {
            Action::Publish(notification) => {
                if next.entries.iter().any(|entry| {
                    entry.notification == notification && entry.phase != Phase::Exiting
                }) {
                    return self;
                }
                if let Some(operation) = notification.operation {
                    if let Some(index) = next.entries.iter().position(|entry| {
                        entry.notification.operation == Some(operation)
                            && entry.notification.kind == NotificationKind::Progress
                    }) {
                        next.sequence = next.sequence.wrapping_add(1);
                        next.entries[index] = Entry {
                            id: NotificationId::new(next.sequence),
                            notification,
                            phase: Phase::Entering,
                        };
                        return Rc::new(next);
                    }
                }
                if next.entries.len() >= QUEUE_LIMIT {
                    if let Some(index) = next
                        .entries
                        .iter()
                        .enumerate()
                        .skip(VISIBLE_LIMIT)
                        .find_map(|(index, entry)| {
                            (entry.notification.lifetime != NotificationLifetime::Persistent)
                                .then_some(index)
                        })
                    {
                        next.entries.remove(index);
                    } else {
                        return self;
                    }
                }
                next.sequence = next.sequence.wrapping_add(1);
                next.entries.push(Entry {
                    id: NotificationId::new(next.sequence),
                    notification,
                    phase: Phase::Entering,
                });
            }
            Action::Show(id) => {
                if let Some(entry) = next
                    .entries
                    .iter_mut()
                    .find(|entry| entry.id == id && entry.phase == Phase::Entering)
                {
                    entry.phase = Phase::Visible;
                }
            }
            Action::Dismiss(id) => {
                if let Some(entry) = next.entries.iter_mut().find(|entry| entry.id == id) {
                    entry.phase = Phase::Exiting;
                }
            }
            Action::Remove(id) => next
                .entries
                .retain(|entry| entry.id != id || entry.phase != Phase::Exiting),
        }
        Rc::new(next)
    }
}
