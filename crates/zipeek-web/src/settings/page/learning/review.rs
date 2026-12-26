use crate::settings::use_preference_value;
use crate::settings::use_preferences_service;
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use zipeek_plugin_web::contexts::notifications::use_notification_bus;
use zipeek_ui::button::Button;
use zipeek_ui::config::*;
use zipeek_ui::typography::Typography;

use zipeek_application::preferences::ReviewFocus;

#[function_component(ReviewSettings)]
pub fn review_settings() -> Html {
    let cap_notifications = use_notification_bus();
    let cap_preferences = use_preferences_service();
    let focus = use_preference_value(|preferences| preferences.review_focus);
    let error = use_state(|| None::<String>);
    let choose = {
        let preferences = cap_preferences.clone();
        let notifications = cap_notifications.configuration.clone();
        let focus = focus.clone();
        let error = error.clone();
        Callback::from(move |value: ReviewFocus| {
            let error = error.clone();
            let focus = focus.clone();
            let notifications = notifications.clone();
            let preferences = preferences.clone();
            spawn_local(async move {
                match preferences
                    .update(|settings| settings.review_focus = value)
                    .await
                {
                    Ok(()) => {
                        focus.set(value);
                        error.set(None);
                        notifications.publish();
                    }
                    Err(message) => error.set(Some(message)),
                }
            });
        })
    };
    html! {
        <div class="space-y-3">
            <ConfigSection
                label="Review focus"
                description="Choose which learning evidence to show in Statistics → Review."
            >
                <ConfigOptionGroup layout={ConfigLayout::Segments}>
                    {for ReviewFocus::ALL.into_iter().map(|(value, label)| {
                        let choose = choose.clone();
                        let onclick = Callback::from(move |_: MouseEvent| choose.emit(value));
                        html! {
                            <Button
                                on_click={onclick}
                                pressed={(*focus == value).to_string()}
                                class={classes!(CONFIG_CHOICE_CLASS, CONFIG_COMPACT_CLASS, "text-sm")}
                            >
                                <>
                                    {label}
                                </>
                            </Button>
                        }
                    })}
                </ConfigOptionGroup>
            </ConfigSection>
            <p class={Typography::Caption.class()}>{"Review evidence is based on recorded attempts. Scheduled review intervals are not available yet."}</p>
            if let Some(message) = error.as_ref() { <p role="alert" class="text-sm text-ink">{message}</p> }
        </div>
    }
}
