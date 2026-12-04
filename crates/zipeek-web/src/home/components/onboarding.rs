use crate::settings::use_preferences_service;
use crate::word_sets::use_word_set_repository;
use wasm_bindgen_futures::spawn_local;
use web_sys::HtmlInputElement;
use yew::prelude::*;
use yew_icons::{Icon, IconData};

use crate::appearance::Preset;
use crate::appearance::use_appearance;

#[derive(Properties, PartialEq)]
pub struct Props {
    pub on_enter: Callback<MouseEvent>,
    pub on_back: Callback<MouseEvent>,
}

#[function_component(OnboardingForm)]
pub fn onboarding_form(props: &Props) -> Html {
    let cap_preferences = use_preferences_service();
    let cap_word_sets = use_word_set_repository();
    let appearance = use_appearance();
    let initial_preset = use_state(|| appearance.preset);
    let original_preset = *initial_preset;
    let selected = use_state(|| original_preset);
    let committed = use_mut_ref(|| false);
    {
        let preview_preset = appearance.preview_preset.clone();
        let committed = committed.clone();
        use_effect_with((), move |_| {
            move || {
                if !*committed.borrow() {
                    preview_preset.emit(original_preset);
                }
            }
        });
    }
    let existing_consent = cap_preferences.recording_enabled();
    let initially_enabled = matches!(&existing_consent, Ok(true));
    let recording_enabled = use_state(move || initially_enabled);
    let saving = use_state_eq(|| false);
    let in_flight = use_mut_ref(|| false);
    let error = use_state(|| None::<String>);
    let on_recording_change = {
        let recording_enabled = recording_enabled.clone();
        let error = error.clone();
        Callback::from(move |event: Event| {
            error.set(None);
            recording_enabled.set(event.target_unchecked_into::<HtmlInputElement>().checked());
        })
    };

    let on_save = {
        let repository = cap_word_sets.clone();
        let preferences = cap_preferences.clone();
        let selected = selected.clone();
        let preview_preset = appearance.preview_preset.clone();
        let committed = committed.clone();
        let recording_enabled = recording_enabled.clone();
        let error = error.clone();
        let on_enter = props.on_enter.clone();
        let saving = saving.clone();
        let in_flight = in_flight.clone();
        Callback::from(move |event: MouseEvent| {
            if *in_flight.borrow() {
                return;
            }
            *in_flight.borrow_mut() = true;
            saving.set(true);
            error.set(None);
            let chosen = *selected;
            let enabled = *recording_enabled;
            let repository = repository.clone();
            let preferences = preferences.clone();
            let committed = committed.clone();
            let preview_preset = preview_preset.clone();
            let on_enter = on_enter.clone();
            let error = error.clone();
            let saving = saving.clone();
            let in_flight = in_flight.clone();
            spawn_local(async move {
                let result = repository.set_learning(enabled).await.and_then(|()| {
                    preferences.update(|settings| settings.preset = chosen.key().to_owned())
                });
                *in_flight.borrow_mut() = false;
                saving.set(false);
                match result {
                    Ok(()) => {
                        *committed.borrow_mut() = true;
                        preview_preset.emit(chosen);
                        on_enter.emit(event);
                    }
                    Err(message) => error.set(Some(message)),
                }
            });
        })
    };
    let on_back = {
        let preview_preset = appearance.preview_preset.clone();
        let on_back = props.on_back.clone();
        Callback::from(move |event: MouseEvent| {
            preview_preset.emit(original_preset);
            on_back.emit(event);
        })
    };
    html! {
        <main data-onboarding-form="" class="mx-auto flex min-h-dvh w-full max-w-4xl flex-col justify-center gap-6 px-5 py-10 text-ink sm:px-8">
            <div class="border border-white/20 bg-[#161b22]/85 text-white shadow-[0_18px_64px_#10141c55] backdrop-blur-[14px] rounded-2xl p-5 sm:p-6">
                <h1 class="text-3xl font-extrabold tracking-tight sm:text-4xl">{"Set up your learning space"}</h1>
                <p class="mt-3 max-w-2xl text-base leading-relaxed text-white/85">{"Choose a theme and decide whether to enable learning history. You can change this later in Settings."}</p>
            </div>
            <fieldset class="rounded-2xl border border-line bg-surface/95 p-4 shadow-lg sm:p-6">
                <legend class="rounded-md bg-surface px-2 font-semibold">{"Theme"}</legend>
                <div class="grid grid-cols-2 gap-3 sm:grid-cols-3 sm:gap-4">
                    {for Preset::ALL.into_iter().map(|preset| {
                        let chosen = *selected == preset;
                        let selected = selected.clone();
                        let error = error.clone();
                        let preview_preset = appearance.preview_preset.clone();
                        let onclick = Callback::from(move |_: MouseEvent| {
                            selected.set(preset);
                            error.set(None);
                            preview_preset.emit(preset);
                        });
                        let tile_classes = classes!(
                            "group",
                            "relative",
                            "rounded-xl",
                            "border-2",
                            "p-2.5",
                            "text-left",
                            "shadow-sm",
                            "transition-[border-color,background-color,box-shadow,transform]",
                            "duration-200",
                            "motion-reduce:transition-none",
                            "hover:-translate-y-0.5",
                            "motion-reduce:hover:transform-none",
                            "hover:shadow-md",
                            "focus-visible:outline-2",
                            "focus-visible:outline-accent",
                            if chosen {
                                classes!("border-accent", "bg-accent-soft")
                            } else {
                                classes!("border-line", "bg-raised")
                            },
                        );
                        html! {
                            <button key={preset.key()} type="button" data-onboarding-theme={preset.key()}
                                aria-pressed={chosen.to_string()} {onclick}
                                class={tile_classes}>
                                <img src={format!("backgrounds/{}", preset.background())} alt="" loading="lazy" class="mb-2 aspect-[2.6/1] w-full rounded-lg object-cover" />
                                <span class="flex items-center justify-between gap-2 text-sm font-semibold">
                                    {preset.name()}
                                    if chosen { <Icon data={IconData::LUCIDE_CHECK} width="17px" height="17px" /> }
                                </span>
                            </button>
                        }
                    })}
                </div>
            </fieldset>
            <fieldset class="rounded-2xl border border-line bg-surface/95 p-4 shadow-lg sm:p-6">
                <legend class="rounded-md bg-surface px-2 font-semibold">{"Learning history"}</legend>
                <label class="flex items-start gap-3 rounded-xl p-1">
                    <input type="checkbox" data-onboarding-recording="" checked={*recording_enabled}
                        onchange={on_recording_change} class="mt-1 size-5 shrink-0 accent-[var(--accent)]" />
                    <span class="flex flex-col gap-1">
                        <span class="font-semibold">{"Enable learning"}</span>
                        <span class="text-sm leading-relaxed text-muted">{"Save learning outcomes, see your progress and receive recall-review recommendations. You can pause recording in Settings without losing saved data."}</span>
                    </span>
                </label>
            </fieldset>
            {if let Err(message) = &existing_consent {
                html! { <p role="alert" class="rounded-lg bg-surface p-3 text-sm text-red-600">{format!("Existing learning-history preference could not be read: {message}. Recording will remain off until you save a valid choice.")}</p> }
            } else { Html::default() }}
            {if let Some(message) = &*error {
                html! { <p role="alert" class="rounded-lg bg-surface p-3 text-sm text-red-600">{message.clone()}</p> }
            } else { Html::default() }}
            <div class="flex flex-wrap gap-3">
                <button type="button" data-onboarding-back="" disabled={*saving} onclick={on_back} class="min-h-11 rounded-xl border border-line bg-surface px-6 font-semibold transition-[background-color,border-color] duration-200 hover:border-accent hover:bg-raised focus-visible:outline-2 focus-visible:outline-accent motion-reduce:transition-none">{"Back"}</button>
                <button type="button" data-onboarding-finish="" disabled={*saving} onclick={on_save} class="min-h-11 rounded-xl bg-brand-action px-7 font-bold text-white shadow-md transition-[background-color,box-shadow,transform] duration-200 hover:-translate-y-0.5 hover:shadow-lg focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent motion-reduce:transform-none motion-reduce:transition-none">{"Start learning"}</button>
            </div>
        </main>
    }
}
