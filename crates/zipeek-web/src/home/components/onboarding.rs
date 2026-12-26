use crate::appearance::*;
use crate::platform::database::context::DatabaseStatus;
use crate::platform::database::hooks::*;
use crate::settings::use_preferences_service;
use crate::shared::request_lifecycle::use_request_scope;
use crate::word_sets::use_word_set_repository;
use wasm_bindgen_futures::spawn_local;
use web_sys::{Element, MouseEvent};
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::Button;
use zipeek_ui::input::SwitchControl;
use zipeek_ui::typography::Typography;

use super::welcome_panel::WelcomePanel;

#[derive(Properties, PartialEq)]
pub struct Props {
    pub on_enter: Callback<MouseEvent>,
    pub on_panel: Callback<Element>,
}

#[derive(Clone, PartialEq, Eq)]
enum Submission {
    Idle,
    Saving,
    Failed(String),
}

struct OnboardingController {
    ready: bool,
    selected: UseStateHandle<Preset>,
    recording_enabled: UseStateHandle<bool>,
    submission: UseStateHandle<Submission>,
    existing_consent: Result<bool, String>,
    on_recording_change: Callback<bool>,
    on_save: Callback<MouseEvent>,
    preview_preset: Callback<Preset>,
}

#[hook]
fn use_onboarding_controller(on_enter: Callback<MouseEvent>) -> OnboardingController {
    let database_status = use_database_status();
    let ready = matches!(database_status, DatabaseStatus::Ready(_));
    let dictionary = use_dictionary();
    let cap_preferences = use_preferences_service();
    let cap_word_sets = use_word_set_repository();
    let appearance = use_appearance();
    let selected = use_state_eq(|| appearance.preset);
    let existing_consent = cap_preferences.recording_enabled();
    let initially_enabled = matches!(&existing_consent, Ok(true));
    let recording_enabled = use_state(move || initially_enabled);
    let submission = use_state_eq(|| Submission::Idle);
    let requests = use_request_scope();
    let on_recording_change = {
        let recording_enabled = recording_enabled.clone();
        let submission = submission.clone();
        Callback::from(move |checked: bool| {
            submission.set(Submission::Idle);
            recording_enabled.set(checked);
        })
    };

    let on_save = {
        let repository = cap_word_sets.clone();
        let preferences = cap_preferences.clone();
        let selected = selected.clone();
        let preview_preset = appearance.preview_preset.clone();
        let recording_enabled = recording_enabled.clone();
        let submission = submission.clone();
        let on_enter = on_enter.clone();
        Callback::from(move |event: MouseEvent| {
            if !ready || dictionary.database().is_err() {
                return;
            }
            let Some(ticket) = requests.try_begin() else {
                return;
            };
            submission.set(Submission::Saving);
            let chosen = *selected;
            let enabled = *recording_enabled;
            let repository = repository.clone();
            let preferences = preferences.clone();
            let preview_preset = preview_preset.clone();
            let on_enter = on_enter.clone();
            let submission = submission.clone();
            let dictionary = dictionary.clone();
            spawn_local(async move {
                let result = match repository.set_learning(enabled).await {
                    Ok(()) => preferences
                        .update(|settings| settings.preset = chosen.key().to_owned())
                        .await
                        .map_err(|message| {
                            format!(
                                "Learning preference saved, but theme could not be saved: {message}"
                            )
                        }),
                    Err(message) => Err(message),
                };
                if !ticket.complete() {
                    return;
                }
                submission.set(Submission::Idle);
                match result {
                    Ok(()) => {
                        preview_preset.emit(chosen);
                        if dictionary.database().is_ok() {
                            on_enter.emit(event);
                        } else {
                            submission.set(Submission::Failed(
                                "Dictionary is no longer ready. Retry after it is available."
                                    .into(),
                            ));
                        }
                    }
                    Err(message) => submission.set(Submission::Failed(message)),
                }
            });
        })
    };
    OnboardingController {
        ready,
        selected,
        recording_enabled,
        submission,
        existing_consent,
        on_recording_change,
        on_save,
        preview_preset: appearance.preview_preset.clone(),
    }
}

#[function_component(OnboardingForm)]
pub fn onboarding_form(props: &Props) -> Html {
    let OnboardingController {
        ready,
        selected,
        recording_enabled,
        submission,
        existing_consent,
        on_recording_change,
        on_save,
        preview_preset,
    } = use_onboarding_controller(props.on_enter.clone());
    let saving = *submission == Submission::Saving;
    html! {
        <main
            data-onboarding-form=""
            class="flex min-h-dvh items-center justify-center px-4 py-6 sm:px-6"
        >
            <WelcomePanel
                on_panel={props.on_panel.clone()}
                class={classes!("p-5", "sm:p-7")}
            >
                <h1 class="text-center font-welcome-serif text-3xl font-semibold leading-tight sm:text-4xl">{"Choose your atmosphere"}</h1>
                <div
                    role="group"
                    aria-label="Theme"
                    class="grid grid-cols-2 gap-2.5 sm:grid-cols-3 sm:gap-3"
                >
                    {for Preset::ALL.into_iter().map(|preset| {
                        let chosen = *selected == preset;
                        let selected = selected.clone();
                        let submission = submission.clone();
                        let preview_preset = preview_preset.clone();
                        let onclick = Callback::from(move |_: MouseEvent| {
                            selected.set(preset);
                            preview_preset.emit(preset);
                            submission.set(Submission::Idle);
                        });
                        let tile_classes = classes!(
                            "rounded-xl", "border-2", "p-1.5", "text-left",
                            "transition-colors", "duration-200", "motion-reduce:transition-none",
                            "focus-visible:outline-2", "focus-visible:outline-offset-2", "focus-visible:outline-white",
                            if chosen {
                                classes!("border-white", "bg-white/20")
                            } else {
                                classes!("border-white/20", "bg-black/15", "hover:bg-white/10")
                            },
                        );
                        html! {
                            <Button
                                key={preset.key()}
                                pressed={chosen.to_string()}
                                disabled={saving}
                                on_click={onclick}
                                class={tile_classes}
                                data={DataAttributes::default().with("data-onboarding-theme", preset.key())}
                            >
                                <img
                                    src={format!("backgrounds/{}", preset.background())}
                                    alt=""
                                    loading="lazy"
                                    class="aspect-[2.4/1] w-full rounded-lg object-cover"
                                />
                                <span class="flex min-h-8 items-center justify-between gap-1 px-1 text-xs font-medium sm:text-sm">
                                    <span class="flex min-w-0 items-center gap-1">
                                        {preset.name()}
                                        <span
                                            aria-hidden="true"
                                            data-cursor-preview={preset.key()}
                                            class="theme-cursor-preview size-6 shrink-0 bg-contain bg-center bg-no-repeat"
                                        />
                                    </span>
                                    if chosen { <Icon data={IconData::LUCIDE_CHECK} width="16px" height="16px" /> }
                                </span>
                            </Button>
                        }
                    })}
                </div>
                <label class="flex cursor-theme-pointer items-center justify-between gap-4 border-t border-white/20 pt-4">
                    <span class="flex min-w-0 flex-col gap-1">
                        <span class={Typography::Heading.class()}>{"Track my learning"}</span>
                        <span class="text-sm leading-relaxed text-white/85">{"Save your progress and get personalised review recommendations. You can pause recording in Settings."}</span>
                    </span>
                        <SwitchControl
                            checked={*recording_enabled}
                            disabled={saving}
                            on_change={on_recording_change}
                            data={DataAttributes::default().with("data-onboarding-recording", "")}
                        />
                </label>
                {if let Err(message) = &existing_consent {
                    html! {
                        <p
                            role="alert"
                            class="rounded-lg bg-black/40 p-3 text-sm text-red-100"
                        >
                            {format!("Existing learning-history preference could not be read: {message}. Recording will remain off until you save a valid choice.")}
                        </p>
                    }
                } else { Html::default() }}
                {if let Submission::Failed(message) = &*submission {
                    html! {
                        <p
                            role="alert"
                            class="rounded-lg bg-black/40 p-3 text-sm text-red-100"
                        >
                            {message.clone()}
                        </p>
                    }
                } else { Html::default() }}
                <div class="flex justify-center">
                    <Button
                        disabled={saving || !ready}
                        on_click={on_save}
                        class="inline-flex min-h-11 items-center justify-center gap-2 rounded-xl bg-welcome-action px-8 font-semibold text-welcome-action-ink transition-colors hover:bg-white disabled:opacity-50 focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-white motion-reduce:transition-none"
                        data={DataAttributes::default().with("data-onboarding-finish", "")}
                    >
                        <>{if saving { "Saving…" } else { "Start" }}</>
                        <span aria-hidden="true"><Icon data={IconData::LUCIDE_PLAY} width="16px" height="16px" /></span>
                    </Button>
                </div>
            </WelcomePanel>
        </main>
    }
}
