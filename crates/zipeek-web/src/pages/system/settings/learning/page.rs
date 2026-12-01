use crate::pages::system::personal_storage::PersonalStoragePanel;
use yew::prelude::*;
use web_sys::HtmlInputElement;
use crate::hooks::use_app_environment;
use crate::preferences::HanziAnimationSpeed;
use yew_icons::{Icon, IconData};

use super::{
    diagnostics::LearningDiagnostics, progress::LearningProgress, recording::RecordingControl,
};

#[function_component(LearningSettings)]
pub(crate) fn learning_settings() -> Html {
    let environment = use_app_environment();
    let tolerance = use_state({
        let preferences = environment.preferences.clone();
        move || preferences.matching_mistake_tolerance()
    });
    let speed = use_state({
        let preferences = environment.preferences.clone();
        move || preferences.hanzi_animation_speed()
    });
    let on_speed = {
        let preferences = environment.preferences.clone();
        let speed = speed.clone();
        Callback::from(move |event: Event| {
            let value = event.target_unchecked_into::<HtmlInputElement>().value();
            if let Some(selected) = HanziAnimationSpeed::from_key(&value) {
                match preferences.set_hanzi_animation_speed(selected) {
                    Ok(()) => speed.set(selected),
                    Err(error) => log::warn!("Could not save Hanzi Writer speed: {error}"),
                }
            }
        })
    };
    let on_tolerance = {
        let preferences = environment.preferences.clone();
        let tolerance = tolerance.clone();
        Callback::from(move |event: Event| {
            let value = event.target_unchecked_into::<HtmlInputElement>().value();
            if let Ok(value) = value.parse::<u8>() {
                match preferences.set_matching_mistake_tolerance(value) {
                    Ok(()) => tolerance.set(value),
                    Err(error) => log::warn!("Could not save Matching assessment policy: {error}"),
                }
            }
        })
    };
    html! {
        <div data-settings-learning="" class="space-y-4">
            <header class="flex items-center gap-3">
                <Icon data={IconData::LUCIDE_GRADUATION_CAP} width="22px" />
                <div>
                    <h2 class="text-xl font-semibold">{"Learning"}</h2>
                    <p class="mt-1 text-sm text-muted">{"Learning preferences and personal data controls."}</p>
                </div>
            </header>
            <div class="grid gap-3 lg:grid-cols-2">
                <RecordingControl />
                <LearningProgress />
            </div>
            <section class="rounded-2xl border border-line bg-surface p-6" data-settings-assessment="">
                <h3 class="text-lg font-semibold text-ink">{"Assessment"}</h3>
                <fieldset class="mt-4 space-y-3" data-matching-mistake-tolerance="">
                    <legend class="text-sm font-semibold text-ink">{"Matching mistake tolerance"}</legend>
                    <p class="text-sm text-muted">{"Mistakes allowed before a completed Matching round is partially correct."}</p>
                    {for [(0_u8, "Strict (0 mistakes)"), (1, "Allow 1 mistake"), (2, "Allow 2 mistakes")].into_iter().map(|(value, label)| html! {
                        <label key={value} class="flex min-h-11 items-center gap-3 text-sm text-ink">
                            <input type="radio" name="matching-mistake-tolerance" value={value.to_string()}
                                checked={*tolerance == value} onchange={on_tolerance.clone()}
                                class="size-4 accent-brand-action" />
                            {label}
                        </label>
                    })}
                </fieldset>
            </section>
            <section class="rounded-2xl border border-line bg-surface p-6" data-settings-hanzi-animation="">
                <h3 class="text-lg font-semibold text-ink">{"Hanzi Writer"}</h3>
                <label for="hanzi-animation-speed" class="mt-4 block text-sm font-semibold text-ink">
                    {"Stroke animation speed"}
                </label>
                <select id="hanzi-animation-speed" value={speed.key()}
                    onchange={on_speed}
                    class="mt-2 min-h-11 w-full max-w-sm rounded-lg border border-line bg-raised px-3 text-sm text-ink">
                    {for HanziAnimationSpeed::ALL.into_iter().map(|(value, label)| html! {
                        <option key={value.key()} value={value.key()} selected={*speed == value}>{label}</option>
                    })}
                </select>
                <p class="mt-2 text-sm text-muted">{"Applies to stroke replay and visual guidance, not drawing accuracy."}</p>
            </section>
            <PersonalStoragePanel />
            <LearningDiagnostics />
        </div>
    }
}
