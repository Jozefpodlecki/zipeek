use yew::prelude::*;

use super::NotificationService;
use zipeek_application::notifications::AppNotifications;

#[hook]
pub fn use_notification_bus() -> AppNotifications {
    use_context::<AppNotifications>().expect("Application notifications provider is required")
}

#[hook]
pub fn use_notification_service() -> NotificationService {
    use_context::<NotificationService>().expect("NotificationProvider required")
}
