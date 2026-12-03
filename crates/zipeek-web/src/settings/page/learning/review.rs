use yew::prelude::*;
use zipeek_ui::config::{ConfigLayout, ConfigOptionGroup, ConfigSection, CONFIG_CHOICE_CLASS, CONFIG_COMPACT_CLASS};

use crate::app::hooks::use_app_environment;
use crate::settings::preferences::ReviewFocus;

#[function_component(ReviewSettings)]
pub(super) fn review_settings() -> Html {
    let environment = use_app_environment();
    let focus = use_state_eq(|| environment.preferences.read().review_focus);
    let error = use_state(|| None::<String>);
    let choose = {
        let preferences = environment.preferences.clone();
        let notifications = environment.notifications.configuration.clone();
        let focus = focus.clone();
        let error = error.clone();
        Callback::from(move |value: ReviewFocus| {
            match preferences.update(|settings| settings.review_focus = value) {
                Ok(()) => { focus.set(value); error.set(None); notifications.publish(); }
                Err(message) => error.set(Some(message)),
            }
        })
    };
    html! {
        <div class="space-y-3">
            <ConfigSection label="Review focus" description="Choose which learning evidence to show in Statistics → Review.">
                <ConfigOptionGroup layout={ConfigLayout::Segments}>
                    {for ReviewFocus::ALL.into_iter().map(|(value, label)| {
                        let choose = choose.clone();
                        let onclick = Callback::from(move |_: MouseEvent| choose.emit(value));
                        html! { <button type="button" {onclick} aria-pressed={(*focus == value).to_string()}
                            class={classes!(CONFIG_CHOICE_CLASS, CONFIG_COMPACT_CLASS, "text-sm")}>{label}</button> }
                    })}
                </ConfigOptionGroup>
            </ConfigSection>
            <p class="text-xs text-muted">{"Review evidence is based on recorded attempts. Scheduled review intervals are not available yet."}</p>
            if let Some(message) = error.as_ref() { <p role="alert" class="text-sm text-ink">{message}</p> }
        </div>
    }
}
