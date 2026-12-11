use zipeek_ui::typography::Typography;
use crate::platform::ai::use_ai_runtime;
use crate::platform::ai_stream_progress::AiStreamProgress;
use crate::platform::browser::use_browser_navigator;
use crate::practice::GrammarSelection;
use crate::settings::use_preferences_service;
use wasm_bindgen_futures::{JsFuture, spawn_local};
use web_sys::{HtmlTextAreaElement, KeyboardEvent};
use yew::prelude::*;
use zipeek_core::material::SentenceOrigin;

use super::SentenceMode;
use super::controls::TranslatorControls;
use super::generation::{
    GenerationAction, GenerationConfiguration, GenerationControls, GenerationTab, TargetWord,
};
use super::insights::TranslatorInsights;
use super::requests::use_translator_requests;
use super::submission::use_translation_submission;
use super::navigation::SentenceToolNavigation;
use super::results::TranslationResults;
use super::state::{TranslationDirection, TranslatorAction, TranslatorState};

fn actionable_translation_error(error: &str) -> String {
    let normalized = error.to_ascii_lowercase();
    if [
        "failed to fetch",
        "connection refused",
        "networkerror",
        "network request failed",
    ]
    .iter()
    .any(|indicator| normalized.contains(indicator))
    {
        "Cannot reach the configured AI service. Check its address and connection in Settings, ensure the service is running, and try again.".to_owned()
    } else {
        error.to_owned()
    }
}

#[derive(Properties, PartialEq)]
pub struct SentenceWorkspaceProps {
    pub initial_mode: SentenceMode,
    pub initial_target: TargetWord,
    pub initial_grammar: GrammarSelection,
    pub initial_source: String,
}

#[function_component(SentenceWorkspace)]
pub fn sentence_workspace(props: &SentenceWorkspaceProps) -> Html {
    let ai_client = use_ai_runtime();
    let cap_navigator = use_browser_navigator();
    let cap_preferences = use_preferences_service();
    let mode = use_state(|| props.initial_mode);
    let generation = use_reducer_eq(|| {
        GenerationConfiguration::new(props.initial_target.clone(), props.initial_grammar)
    });
    let generation_tab = use_state_eq(|| {
        if generation.ready() {
            GenerationTab::Generate
        } else {
            GenerationTab::Vocabulary
        }
    });
    let state = use_reducer(|| {
        let mut state = TranslatorState::default();
        state.source = props.initial_source.clone();
        if props.initial_mode != SentenceMode::Translate {
            state.direction = TranslationDirection::ChineseToEnglish;
        }
        state
    });
    let requests = use_translator_requests();
    let configured = ai_client.configuration();
    let on_generation_change = {
        let generation = generation.dispatcher();
        let state = state.clone();
        let requests = requests.clone();
        Callback::from(move |action: GenerationAction| {
            requests.invalidate();
            generation.dispatch(action);
            state.dispatch(TranslatorAction::Clear);
        })
    };
    let on_generation_tab = {
        let generation_tab = generation_tab.clone();
        Callback::from(move |tab| generation_tab.set(tab))
    };

    let on_source = {
        let state = state.clone();
        let requests = requests.clone();
        Callback::from(move |event: InputEvent| {
            requests.invalidate();
            state.dispatch(TranslatorAction::EditSource(
                event.target_unchecked_into::<HtmlTextAreaElement>().value(),
            ));
        })
    };

    let on_direction = {
        let state = state.clone();
        let requests = requests.clone();
        Callback::from(move |direction: TranslationDirection| {
            requests.invalidate();
            state.dispatch(TranslatorAction::SetDirection(direction));
        })
    };

    let model_ready = !configured.model.trim().is_empty();
    let on_translate = use_translation_submission(
        ai_client,
        state.clone(),
        requests.clone(),
        *mode,
        (*generation).clone(),
        model_ready,
    );

    let on_keydown = {
        let on_translate = on_translate.clone();
        Callback::from(move |event: KeyboardEvent| {
            if event.key() == "Enter"
                && (event.ctrl_key() || event.meta_key())
                && !event.is_composing()
            {
                event.prevent_default();
                on_translate.emit(());
            }
        })
    };

    let on_clear = {
        let state = state.clone();
        let requests = requests.clone();
        Callback::from(move |_: MouseEvent| {
            requests.invalidate();
            state.dispatch(TranslatorAction::Clear);
        })
    };

    let on_copy = {
        let navigator = cap_navigator.clone();
        let state = state.clone();
        let requests = requests.clone();
        Callback::from(move |text: String| {
            let ticket = requests.begin_copy();
            if !ticket.is_current() {
                return;
            }
            let clipboard = navigator.clipboard();
            let state = state.clone();
            state.dispatch(TranslatorAction::CopyStatus("Copying…".to_owned()));
            spawn_local(async move {
                let message = JsFuture::from(clipboard.write_text(&text))
                    .await
                    .map(|_| "Copied translation to clipboard.")
                    .unwrap_or("Clipboard is unavailable or permission denied. Select and copy the translation manually.");
                if ticket.complete() {
                    state.dispatch(TranslatorAction::CopyStatus(message.to_owned()));
                }
            });
        })
    };


    let on_mode = {
        let mode = mode.clone();
        let state = state.clone();
        let requests = requests.clone();
        Callback::from(move |value: SentenceMode| {
            if *mode == value {
                return;
            }
            requests.invalidate();
            mode.set(value);
            state.dispatch(TranslatorAction::Clear);
            let direction = if value == SentenceMode::Translate {
                TranslationDirection::EnglishToChinese
            } else {
                TranslationDirection::ChineseToEnglish
            };
            state.dispatch(TranslatorAction::SetDirection(direction));
        })
    };

    let translation_analysis_content = {
        if let Some(analysis) = &state.analysis {
            html! {
                <TranslatorInsights
                    direction={state.direction.clone()}
                    source={state.source.clone()}
                    analysis={analysis.clone()}
                    verified={state.verified.clone()}
                />
            }
        } else if let Some(warning) = &state.analysis_warning {
            html! {
                <p
                    role="status"
                    class="rounded-xl border border-line bg-surface p-4 text-sm text-muted"
                >
                    {warning.clone()}
                </p>
            }
        } else {
            Html::default()
        }
    };
    let translation_error_message = {
        if state.error.is_empty() {
            Html::default()
        } else {
            html! {
                <p
                    role="alert"
                    class="rounded-xl border border-line bg-surface p-4 text-sm"
                >
                    {actionable_translation_error(&state.error)}
                </p>
            }
        }
    };

    let translation_progress_indicator = {
        if state.busy {
            html! {
                <AiStreamProgress
                    phase={state.progress_phase.clone()}
                    received_chars={state.progress_chars}
                />
            }
        } else {
            Html::default()
        }
    };
    html! {
        <section
            data-component="translate-sentence-page"
            data-state={if state.busy { "translating" } else if !state.error.is_empty() { "error" } else if !state.result.is_empty() { "ready" } else { "idle" }}
            class="mx-auto flex w-full max-w-6xl min-w-0 flex-col gap-4 px-3 py-5 sm:px-5"
        >
            <SentenceToolNavigation mode={*mode} {model_ready} {on_mode} />
            if *mode == SentenceMode::Generate {
                <GenerationControls configuration={(*generation).clone()} active={*generation_tab}
                    busy={state.busy} {model_ready}
                    on_change={on_generation_change} on_tab={on_generation_tab} on_submit={on_translate.reform(|_: MouseEvent| ())} />
            } else {
            <TranslatorControls
                analyse_only={*mode == SentenceMode::Analyse}
                direction={state.direction.clone()}
                source={state.source.clone()}
                busy={state.busy}
                {model_ready}
                on_direction={on_direction}
                on_source={on_source}
                on_keydown={on_keydown}
                on_clear={on_clear}
                on_submit={on_translate.reform(|_: MouseEvent| ())}
            />
            }
            if *mode != SentenceMode::Generate || *generation_tab == GenerationTab::Generate {
            if *mode == SentenceMode::Generate && !state.source.is_empty() && state.result.is_empty() && !state.busy {
                <section class="rounded-xl border border-line bg-surface p-4 space-y-2">
                    <p class={Typography::Caption.class()}>{"Generated sentence (analysis unavailable)"}</p>
                    <p lang="zh-Hans" class={cap_preferences.exercise_typography().prompt()}>
                        {&state.source}
                    </p>
                </section>
            }
            {translation_error_message}
            {translation_progress_indicator}
            <TranslationResults
                origin={match *mode { SentenceMode::Generate => SentenceOrigin::Generated, SentenceMode::Translate => SentenceOrigin::Translation, SentenceMode::Analyse => SentenceOrigin::Manual }}
                direction={state.direction.clone()}
                source={state.source.clone()}
                result={state.result.clone()}
                analysis={state.analysis.clone()}
                busy={state.busy}
                copy_status={state.copy_status.clone()}
                on_copy={on_copy}
            />
            {translation_analysis_content}
            }
        </section>
    }
}
