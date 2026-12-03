use yew::prelude::*;

use super::{AppNotifications, NotificationService};

#[hook]
pub fn use_notification_bus() -> AppNotifications {
    use_context::<AppNotifications>().expect("Application notifications provider is required")
}

#[hook]
pub fn use_notification_service() -> NotificationService {
    use_context::<NotificationService>().expect("NotificationProvider required")
}
