use std::cell::Cell;
use zipeek_db::query_export::ExportReceipt;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct NotificationId(u64);

impl NotificationId {
    pub(super) fn new(value: u64) -> Self {
        Self(value)
    }

    pub fn key(self) -> u64 {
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
pub enum NotificationLifetime {
    Timed(u32),
    Persistent,
}

impl NotificationKind {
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
    pub fn new(kind: NotificationKind, title: impl Into<String>, message: Option<String>) -> Self {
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

