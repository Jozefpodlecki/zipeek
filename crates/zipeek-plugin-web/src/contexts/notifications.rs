use yew::prelude::*;
use zipeek_application::notifications::{AppNotifications, Notification, NotificationKind};

#[derive(Clone, PartialEq)]
pub struct NotificationService(Callback<Notification>);

impl NotificationService {
    pub fn new(publish: Callback<Notification>) -> Self {
        Self(publish)
    }

    pub fn publish(&self, notification: Notification) {
        self.0.emit(notification);
    }

    pub fn success(&self, text: impl Into<String>) {
        self.publish(Notification::new(NotificationKind::Success, text, None));
    }

    pub fn error(&self, text: impl Into<String>) {
        self.publish(Notification::new(NotificationKind::Error, text, None));
    }
}

#[hook]
pub fn use_notification_bus() -> AppNotifications {
    use_context::<AppNotifications>().expect("Application notifications provider is required")
}

#[hook]
pub fn use_notification_service() -> NotificationService {
    use_context::<NotificationService>().expect("NotificationProvider required")
}
