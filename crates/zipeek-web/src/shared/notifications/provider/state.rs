use std::{cell::Cell, rc::Rc};
use yew::Reducible;
use yew_icons::IconData;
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
pub enum NotificationKind {
    Success,
    Information,
    Warning,
    Error,
    Export,
    Progress,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum NotificationLifetime {
    Timed(u32),
    Persistent,
}

impl NotificationKind {
    pub(super) fn icon(self) -> IconData {
        match self {
            Self::Success => IconData::LUCIDE_CHECK,
            Self::Information => IconData::LUCIDE_INFO,
            Self::Warning => IconData::LUCIDE_ALERT_TRIANGLE,
            Self::Error => IconData::LUCIDE_X,
            Self::Export => IconData::LUCIDE_DOWNLOAD,
            Self::Progress => IconData::LUCIDE_REFRESH_CW,
        }
    }

    pub fn lifetime(self) -> NotificationLifetime {
        match self {
            Self::Success | Self::Information => NotificationLifetime::Timed(4000),
            Self::Warning => NotificationLifetime::Timed(8000),
            Self::Error | Self::Progress => NotificationLifetime::Persistent,
            Self::Export => NotificationLifetime::Timed(12000),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExportOperation(u64);

thread_local! {
    static NEXT_EXPORT: Cell<u64> = const { Cell::new(0) };
}

impl ExportOperation {
    pub fn new() -> Self {
        NEXT_EXPORT.with(|next| {
            let id = next.get().wrapping_add(1);
            next.set(id);
            Self(id)
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notification {
    pub kind: NotificationKind,
    pub title: String,
    pub message: Option<String>,
    pub lifetime: NotificationLifetime,
    pub receipt: Option<ExportReceipt>,
    pub operation: Option<ExportOperation>,
}

impl Notification {
    pub fn new(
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

