use zipeek_plugin_web::contexts::notifications::use_notification_bus;
use yew::prelude::*;
use zipeek_application::notifications::*;

#[hook]
pub fn use_speech_events(publish: Callback<Notification>) {
    let notifications = use_notification_bus().speech.clone();
    use_effect_with((notifications, publish), move |(notifications, publish)| {
        let publish = publish.clone();
        let subscription = notifications.subscribe(move |notification| {
            let message = match notification {
                SpeechNotification::PlaybackSourceSelected => return,
                SpeechNotification::Unavailable => Notification::new(
                    NotificationKind::Error,
                    "Pronunciation unavailable",
                    Some("Mandarin audio could not play.".into()),
                ),
            };
            publish.emit(message);
        });
        move || drop(subscription)
    });
}
