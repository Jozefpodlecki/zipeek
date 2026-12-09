use zipeek_ui::typography::Typography;
use zipeek_ui::navigation::Segment;
use crate::courses::use_material_repository;
use crate::dictionary::use_word_query_service;
use crate::platform::ai::{self, use_ai_runtime};
use crate::platform::ai_stream_progress::AiStreamProgress;
use crate::platform::browser::use_browser_navigator;
use crate::practice::GrammarSelection;
use crate::settings::use_preferences_service;
use wasm_bindgen_futures::{JsFuture, spawn_local};
use web_sys::{HtmlTextAreaElement, KeyboardEvent};
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_core::material::SentenceOrigin;

use super::SentenceMode;
use super::controls::TranslatorControls;
use super::generation::{
    GenerationAction, GenerationConfiguration, GenerationControls, GenerationTab, TargetWord,
};
use super::insights::TranslatorInsights;
use super::requests::RequestState;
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
    let word_queries = use_word_query_service();
    let courses = use_material_repository();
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
    let requests = use_mut_ref(RequestState::default);
    let configured = ai_client.configuration();
    let on_generation_change = {
        let generation = generation.dispatcher();
        let state = state.clone();
        let requests = requests.clone();
        Callback::from(move |action: GenerationAction| {
            requests.borrow_mut().invalidate();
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
            requests.borrow_mut().invalidate();
            state.dispatch(TranslatorAction::EditSource(
                event.target_unchecked_into::<HtmlTextAreaElement>().value(),
            ));
        })
    };

    let on_direction = {
        let state = state.clone();
        let requests = requests.clone();
        Callback::from(move |direction: TranslationDirection| {
            requests.borrow_mut().invalidate();
            state.dispatch(TranslatorAction::SetDirection(direction));
        })
    };

    let on_translate = {
        let ai_client = ai_client.clone();
        let word_queries = word_queries.clone();
        let courses = courses.clone();
        let state = state.clone();
        let requests = requests.clone();
        let mode = *mode;
        let generation = (*generation).clone();
        let model_ready = !configured.model.trim().is_empty();
        Callback::from(move |_: ()| {
            if state.busy
                || !model_ready
                || (mode != SentenceMode::Generate && state.source.trim().is_empty())
                || (mode == SentenceMode::Generate && !generation.ready())
            {
                return;
            }
            let input = state.source.clone();
            let direction = if mode == SentenceMode::Translate {
                state.direction.code()
            } else {
                "zh-en"
            }
            .to_owned();
            let ticket = requests.borrow_mut().begin_translation();
            state.dispatch(TranslatorAction::BeginRequest);

            let state = state.clone();
            let requests = requests.clone();
            let word_queries = word_queries.clone();
            let courses = courses.clone();
            let ai_client = ai_client.clone();
            let generation = generation.clone();
            spawn_local(async move {
                let input = if mode == SentenceMode::Generate {
                    state.dispatch(TranslatorAction::Progress {
                        phase: "Generating example sentence".to_owned(),
                        received_chars: 0,
                    });
                    let chosen = if generation.grammar.all() {
                        None
                    } else {
                        match courses.grammar_catalogue().await {
                            Ok(rows) => {
                                if !requests.borrow().accepts_translation(ticket) {
                                    return;
                                }
                                let effective = rows
                                    .into_iter()
                                    .filter(|row| generation.grammar.contains(row.id))
                                    .collect::<Vec<_>>();
                                if effective.is_empty() {
                                    state.dispatch(TranslatorAction::Fail(
                                        "No selected grammar patterns are available.".to_owned(),
                                    ));
                                    return;
                                }
                                effective.get((ticket as usize) % effective.len()).cloned()
                            }
                            Err(error) => {
                                if requests.borrow().accepts_translation(ticket) {
                                    state.dispatch(TranslatorAction::Fail(error.to_string()));
                                }
                                return;
                            }
                        }
                    };
                    let result = ai_client
                        .generate_sentence(
                            generation.vocabulary.words(),
                            generation.complexity,
                            chosen
                                .as_ref()
                                .map(|row| (row.label.as_str(), row.explanation.as_str())),
                        )
                        .await;
                    if !requests.borrow().accepts_translation(ticket) {
                        return;
                    }
                    match result {
                        Ok(sentence) => {
                            state.dispatch(TranslatorAction::GeneratedSource(sentence.clone()));
                            sentence
                        }
                        Err(error) => {
                            state.dispatch(TranslatorAction::Fail(error));
                            return;
                        }
                    }
                } else {
                    input
                };
                let response = ai_client
                    .translate_and_analyze_with_progress(
                        &input,
                        &direction,
                        |phase, received_chars| {
                            if requests.borrow().accepts_translation(ticket) {
                                state.dispatch(TranslatorAction::Progress {
                                    phase: phase.to_owned(),
                                    received_chars,
                                });
                            }
                        },
                    )
                    .await;
                if !requests.borrow().accepts_translation(ticket) {
                    return;
                }
                match response {
                    Ok(outcome) => {
                        let ai::TranslationOutcome {
                            text,
                            analysis,
                            warning,
                        } = outcome;
                        let mut verified = None;
                        if let Some(ref details) = analysis {
                            let result = word_queries
                                .verify_sentence_vocabulary(&details.vocabulary)
                                .await
                                .map_err(|error| error.to_string());
                            if !requests.borrow().accepts_translation(ticket) {
                                return;
                            }
                            verified = Some(result);
                        }
                        state.dispatch(TranslatorAction::Resolve {
                            text,
                            analysis,
                            verified,
                            warning,
                        });
                    }
                    Err(error) => state.dispatch(TranslatorAction::Fail(error)),
                }
            });
        })
    };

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
            requests.borrow_mut().invalidate();
            state.dispatch(TranslatorAction::Clear);
        })
    };

    let on_copy = {
        let navigator = cap_navigator.clone();
        let state = state.clone();
        let requests = requests.clone();
        Callback::from(move |text: String| {
            let (ticket, copy_ticket) = requests.borrow_mut().begin_copy();
            let clipboard = navigator.clipboard();
            let state = state.clone();
            let requests = requests.clone();
            state.dispatch(TranslatorAction::CopyStatus("Copying…".to_owned()));
            spawn_local(async move {
                let message = JsFuture::from(clipboard.write_text(&text))
                    .await
                    .map(|_| "Copied translation to clipboard.")
                    .unwrap_or("Clipboard is unavailable or permission denied. Select and copy the translation manually.");
                if requests.borrow().accepts_copy(ticket, copy_ticket) {
                    state.dispatch(TranslatorAction::CopyStatus(message.to_owned()));
                }
            });
        })
    };

    {
        let requests = requests.clone();
        use_effect_with((), move |_| move || requests.borrow_mut().invalidate());
    }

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
            <header class="flex items-center justify-between gap-2">
                <h1 class={Typography::Subheading.class()}>{"Sentences"}</h1>
                if configured.model.trim().is_empty() {
                    <details class="relative" data-sentence-model-warning="">
                        <summary aria-label="AI model not configured" title="AI model not configured" class="flex size-9 cursor-theme-pointer list-none items-center justify-center rounded-lg text-amber-600 hover:bg-raised dark:text-amber-300 [&::-webkit-details-marker]:hidden">
                            <Icon data={IconData::LUCIDE_ALERT_TRIANGLE} width="20px" />
                        </summary>
                        <div class="absolute right-0 z-40 mt-1 w-64 max-w-[80vw] space-y-2 rounded-lg border border-line bg-canvas p-3 text-sm shadow-lg">
                            <p>{"Configure an AI model to enable sentence tools."}</p>
                            <a href="#/settings?section=ai" class="text-accent underline">{"Open AI settings"}</a>
                        </div>
                    </details>
                }
            </header>
            <nav aria-label="Sentence tools" class="flex flex-wrap gap-x-5 border-b border-line">
                {for [(SentenceMode::Translate, "Translate", IconData::LUCIDE_LANGUAGES), (SentenceMode::Generate, "Generate", IconData::LUCIDE_WAND_2), (SentenceMode::Analyse, "Analyse", IconData::LUCIDE_SEARCH)].into_iter().map(|(value, label, icon)| {
                    let mode = mode.clone();
                    let selected = *mode == value;
                    let state = state.clone();
                    let requests = requests.clone();
                    let onclick = Callback::from(move |_: MouseEvent| {
                        if *mode == value { return; }
                        requests.borrow_mut().invalidate();
                        mode.set(value);
                        state.dispatch(TranslatorAction::Clear);
                        state.dispatch(TranslatorAction::SetDirection(if value == SentenceMode::Translate { TranslationDirection::EnglishToChinese } else { TranslationDirection::ChineseToEnglish }));
                    });
                    html! { <Segment on_select={onclick} selected={selected} class={classes!("flex", "min-h-10", "items-center", "justify-center", "gap-2", "border-b-2", "px-1", "text-sm", if selected { "border-accent text-ink" } else { "border-transparent text-muted hover:text-ink" })}><Icon data={icon} width="17px" />{label}</Segment> }
                })}
            </nav>
            if *mode == SentenceMode::Generate {
                <GenerationControls configuration={(*generation).clone()} active={*generation_tab}
                    busy={state.busy} model_ready={!configured.model.trim().is_empty()}
                    on_change={on_generation_change} on_tab={on_generation_tab} on_submit={on_translate.reform(|_: MouseEvent| ())} />
            } else {
            <TranslatorControls
                analyse_only={*mode == SentenceMode::Analyse}
                direction={state.direction.clone()}
                source={state.source.clone()}
                busy={state.busy}
                model_ready={!configured.model.trim().is_empty()}
                on_direction={on_direction}
                on_source={on_source}
                on_keydown={on_keydown}
                on_clear={on_clear}
                on_submit={on_translate.reform(|_: MouseEvent| ())}
            />
            }
            if *mode != SentenceMode::Generate || *generation_tab == GenerationTab::Generate {
            if *mode == SentenceMode::Generate && !state.source.is_empty() && state.result.is_empty() && !state.busy {
                <section class="rounded-xl border border-line bg-surface p-4 space-y-2"><p class={Typography::Caption.class()}>{"Generated sentence (analysis unavailable)"}</p><p lang="zh-Hans" class={cap_preferences.exercise_typography().prompt()}>{&state.source}</p></section>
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
