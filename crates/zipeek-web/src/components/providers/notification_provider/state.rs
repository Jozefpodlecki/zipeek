use std::{cell::Cell, rc::Rc};
use yew::Reducible;
use zipeek_services::file_export::ExportReceipt;

const QUEUE_LIMIT: usize = 24;
pub(super) const VISIBLE_LIMIT: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) struct NotificationId(u64);

impl NotificationId {
    pub(super) fn key(self) -> u64 {
        self.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NotificationKind {
    Success,
    Information,
    Warning,
    Error,
    Export,
    Progress,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NotificationLifetime {
    Timed(u32),
    Persistent,
}

impl NotificationKind {
    pub(crate) fn lifetime(self) -> NotificationLifetime {
        match self {
            Self::Success | Self::Information => NotificationLifetime::Timed(4000),
            Self::Warning => NotificationLifetime::Timed(8000),
            Self::Error | Self::Progress => NotificationLifetime::Persistent,
            Self::Export => NotificationLifetime::Timed(12000),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ExportOperation(u64);

thread_local! {
    static NEXT_EXPORT: Cell<u64> = const { Cell::new(0) };
}

impl ExportOperation {
    pub(crate) fn new() -> Self {
        NEXT_EXPORT.with(|next| {
            let id = next.get().wrapping_add(1);
            next.set(id);
            Self(id)
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Notification {
    pub kind: NotificationKind,
    pub title: String,
    pub message: Option<String>,
    pub lifetime: NotificationLifetime,
    pub receipt: Option<ExportReceipt>,
    pub operation: Option<ExportOperation>,
}

impl Notification {
    pub(crate) fn new(
        kind: NotificationKind,
        title: impl Into<String>,
        message: Option<String>,
    ) -> Self {
        Self {
            kind,
            title: title.into(),
            message,
            lifetime: kind.lifetime(),
            receipt: None,
            operation: None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Phase {
    Entering,
    Visible,
    Exiting,
}

#[derive(Clone, PartialEq)]
pub(super) struct Entry {
    pub id: NotificationId,
    pub notification: Notification,
    pub phase: Phase,
}

#[derive(Clone, Default, PartialEq)]
pub(super) struct NotificationState {
    sequence: u64,
    pub entries: Vec<Entry>,
}

pub(super) enum Action {
    Publish(Notification),
    Show(NotificationId),
    Dismiss(NotificationId),
    Remove(NotificationId),
}

impl Reducible for NotificationState {
    type Action = Action;

    fn reduce(self: Rc<Self>, action: Action) -> Rc<Self> {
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
                            id: NotificationId(next.sequence),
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
                    id: NotificationId(next.sequence),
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn completion_replaces_only_its_progress_and_ignores_stale_timer_actions() {
        let operation = ExportOperation::new();
        let mut progress = Notification::new(NotificationKind::Progress, "Exporting", None);
        progress.operation = Some(operation);
        let state = Rc::new(NotificationState::default()).reduce(Action::Publish(progress));
        let stale = state.entries[0].id;
        let state = state.reduce(Action::Publish(Notification::new(
            NotificationKind::Error,
            "Unrelated failure",
            None,
        )));
        let mut completed = Notification::new(NotificationKind::Export, "Exported", None);
        completed.operation = Some(operation);
        let state = state.reduce(Action::Publish(completed));
        let state = state
            .reduce(Action::Show(stale))
            .reduce(Action::Dismiss(stale))
            .reduce(Action::Remove(stale));
        assert_eq!(state.entries.len(), 2);
        assert_eq!(state.entries[0].notification.kind, NotificationKind::Export);
        assert_ne!(state.entries[0].id.key(), stale.key());
        assert_eq!(state.entries[0].phase, Phase::Entering);
        assert_eq!(state.entries[1].notification.kind, NotificationKind::Error);
    }

    #[test]
    fn failures_and_progress_persist_while_information_expires() {
        assert_eq!(
            NotificationKind::Information.lifetime(),
            NotificationLifetime::Timed(4000)
        );
        assert_eq!(
            NotificationKind::Error.lifetime(),
            NotificationLifetime::Persistent
        );
        assert_eq!(
            NotificationKind::Progress.lifetime(),
            NotificationLifetime::Persistent
        );
        assert_eq!(
            NotificationKind::Export.lifetime(),
            NotificationLifetime::Timed(12000)
        );
    }

    #[test]
    fn persistent_queue_is_bounded_but_pending_progress_can_complete() {
        let operation = ExportOperation::new();
        let mut progress = Notification::new(NotificationKind::Progress, "Exporting", None);
        progress.operation = Some(operation);
        let mut state = Rc::new(NotificationState::default()).reduce(Action::Publish(progress));
        for index in 0..QUEUE_LIMIT {
            state = state.reduce(Action::Publish(Notification::new(
                NotificationKind::Error,
                index.to_string(),
                None,
            )));
        }
        assert_eq!(state.entries.len(), QUEUE_LIMIT);
        let mut completed = Notification::new(NotificationKind::Export, "Complete", None);
        completed.operation = Some(operation);
        state = state.reduce(Action::Publish(completed));
        assert_eq!(state.entries.len(), QUEUE_LIMIT);
        assert_eq!(state.entries[0].notification.kind, NotificationKind::Export);
    }

    #[test]
    fn deduplicates_and_preserves_other_notifications() {
        let first = Notification::new(NotificationKind::Warning, "Speech fallback", None);
        let second = Notification::new(NotificationKind::Error, "Export failed", None);
        let state = Rc::new(NotificationState::default()).reduce(Action::Publish(first.clone()));
        let state = state.reduce(Action::Publish(first));
        let state = state.reduce(Action::Publish(second));
        assert_eq!(state.entries.len(), 2);
        let id = state.entries[0].id;
        let state = state
            .reduce(Action::Show(id))
            .reduce(Action::Dismiss(id))
            .reduce(Action::Remove(id));
        assert_eq!(state.entries.len(), 1);
        assert_eq!(state.entries[0].notification.kind, NotificationKind::Error);
    }

    #[test]
    fn queue_is_bounded_and_stale_removal_cannot_remove_visible_entry() {
        let mut state = Rc::new(NotificationState::default());
        for n in 0..100 {
            state = state.reduce(Action::Publish(Notification::new(
                NotificationKind::Success,
                n.to_string(),
                None,
            )));
        }
        assert_eq!(state.entries.len(), QUEUE_LIMIT);
        let id = state.entries[0].id;
        state = state.reduce(Action::Show(id)).reduce(Action::Remove(id));
        assert_eq!(state.entries[0].id, id);
    }
}
