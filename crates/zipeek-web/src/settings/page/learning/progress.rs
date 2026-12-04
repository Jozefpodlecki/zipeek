use crate::settings::use_preferences_service;
use yew::prelude::*;
use zipeek_ui::config::{
    CONFIG_CHOICE_CLASS, CONFIG_COMPACT_CLASS, ConfigLayout, ConfigOptionGroup, ConfigSection,
};

use crate::settings::preferences::HanziAnimationSpeed;

#[function_component(ProgressionSettings)]
pub fn progression_settings() -> Html {
    let cap_preferences = use_preferences_service();
    let tolerance = use_state_eq(|| cap_preferences.matching_mistake_tolerance());
    let speed = use_state_eq(|| cap_preferences.hanzi_animation_speed());
    let error = use_state(|| None::<String>);
    let set_tolerance = {
        let preferences = cap_preferences.clone();
        let tolerance = tolerance.clone();
        let error = error.clone();
        Callback::from(
            move |value: u8| match preferences.set_matching_mistake_tolerance(value) {
                Ok(()) => {
                    tolerance.set(value);
                    error.set(None);
                }
                Err(message) => error.set(Some(message)),
            },
        )
    };
    let set_speed = {
        let preferences = cap_preferences.clone();
        let speed = speed.clone();
        let error = error.clone();
        Callback::from(move |value: HanziAnimationSpeed| {
            match preferences.set_hanzi_animation_speed(value) {
                Ok(()) => {
                    speed.set(value);
                    error.set(None);
                }
                Err(message) => error.set(Some(message)),
            }
        })
    };
    html! {
        <div class="space-y-5">
            <section data-settings-assessment="" data-matching-mistake-tolerance="">
                <ConfigSection label="Matching mistake tolerance" description="Allowed mistakes before a completed Matching round is partially correct. Applies to new sessions.">
                    <ConfigOptionGroup layout={ConfigLayout::Segments}>
                        {for [(0_u8, "Strict (0)"), (1, "1 mistake"), (2, "2 mistakes")].into_iter().map(|(value, label)| {
                            let set_tolerance = set_tolerance.clone();
                            let onclick = Callback::from(move |_: MouseEvent| set_tolerance.emit(value));
                            html! { <button key={value} type="button" aria-pressed={(*tolerance == value).to_string()}
                                {onclick} class={classes!(CONFIG_CHOICE_CLASS, CONFIG_COMPACT_CLASS, "text-sm")}>{label}</button> }
                        })}
                    </ConfigOptionGroup>
                </ConfigSection>
            </section>
            <section data-settings-hanzi-animation="" class="border-t border-line pt-4">
                <ConfigSection label="Stroke animation speed" description="Controls Hanzi replay and visual guidance, not assessment accuracy.">
                    <ConfigOptionGroup layout={ConfigLayout::Segments}>
                        {for HanziAnimationSpeed::ALL.into_iter().map(|(value, label)| {
                            let set_speed = set_speed.clone();
                            let onclick = Callback::from(move |_: MouseEvent| set_speed.emit(value));
                            html! { <button key={value.key()} type="button" aria-pressed={(*speed == value).to_string()}
                                {onclick} class={classes!(CONFIG_CHOICE_CLASS, CONFIG_COMPACT_CLASS, "text-sm")}>{label}</button> }
                        })}
                    </ConfigOptionGroup>
                </ConfigSection>
            </section>
            if let Some(message) = error.as_ref() { <p role="alert" class="text-sm text-ink">{message}</p> }
        </div>
    }
}
