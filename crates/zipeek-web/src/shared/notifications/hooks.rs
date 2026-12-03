use yew::prelude::*;

#[hook]
pub(crate) fn use_notification_bus() -> crate::shared::notifications::service::AppNotifications {
    use_context::<crate::shared::notifications::service::AppNotifications>().expect("Application notifications provider is required")
}
