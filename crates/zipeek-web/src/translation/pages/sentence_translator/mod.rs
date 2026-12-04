use crate::courses::use_course_repository;
use crate::platform::ai::use_ai_runtime;
use crate::platform::browser::use_browser_navigator;
use crate::settings::use_preferences_service;
use wasm_bindgen_futures::JsFuture;
mod controls;
mod generation;
mod insights;
mod results;
mod state;

use crate::app::use_query_params;
use crate::dictionary::use_word_query_service;
use crate::practice::GrammarSelection;
use generation::{GenerationControls, TargetWord};
use wasm_bindgen_futures::spawn_local;
use web_sys::{HtmlTextAreaElement, KeyboardEvent};
use yew::prelude::*;
use yew_icons::{Icon, IconData};

use crate::platform::ai;
use crate::platform::ai_stream_progress::AiStreamProgress;
use controls::TranslatorControls;
use insights::TranslatorInsights;
use results::TranslationResults;
use state::{TranslationDirection, TranslatorAction, TranslatorState};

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

#[derive(Clone, Copy, PartialEq, Eq)]
enum SentenceMode {
    Translate,
    Generate,
    Analyse,
}

#[function_component(SentencesPage)]
pub fn sentences_page() -> Html {
    let params = use_query_params();
    let target = TargetWord {
        hanzi: params
            .get("word")
            .filter(|value| value.chars().count() <= 32)
            .cloned()
            .unwrap_or_default(),
        pinyin: params
            .get("pinyin")
            .filter(|value| value.chars().count() <= 128)
            .cloned()
            .unwrap_or_default(),
        meaning: params
            .get("meaning")
            .filter(|value| value.chars().count() <= 1000)
            .cloned()
            .unwrap_or_default(),
    };
    let grammar = params
        .get("grammar")
        .and_then(|value| value.parse::<u16>().ok())
        .map(|id| GrammarSelection::default().toggle(id))
        .unwrap_or_default();
    let source = params
        .get("source")
        .filter(|value| value.chars().count() <= 4000)
        .cloned()
        .unwrap_or_default();
    let mode = match params.get("mode").map(String::as_str) {
        Some("analyse") => SentenceMode::Analyse,
        Some("generate") => SentenceMode::Generate,
        Some("translate") => SentenceMode::Translate,
        _ if !target.hanzi.is_empty() || !grammar.all() => SentenceMode::Generate,
        _ => SentenceMode::Translate,
    };
    let key = format!(
        "{:?}|{}|{}|{}|{}|{}",
        params.get("mode"),
        target.hanzi,
        target.pinyin,
        target.meaning,
        params
            .get("grammar")
            .map(String::as_str)
            .unwrap_or_default(),
        source
    );
    html! { <main data-component="sentences-page" class="w-full min-w-0"><SentenceWorkspace key={key} initial_mode={mode} initial_target={target} initial_grammar={grammar} initial_source={source} /></main> }
}

#[derive(Properties, PartialEq)]
struct SentenceWorkspaceProps {
    initial_mode: SentenceMode,
    initial_target: TargetWord,
    initial_grammar: GrammarSelection,
    initial_source: String,
}

#[function_component(SentenceWorkspace)]
fn sentence_workspace(props: &SentenceWorkspaceProps) -> Html {
    let ai_client = use_ai_runtime();
    let cap_navigator = use_browser_navigator();
    let cap_preferences = use_preferences_service();
    let word_queries = use_word_query_service();
    let courses = use_course_repository();
    let mode = use_state(|| props.initial_mode);
    let target = use_state(|| props.initial_target.clone());
    let grammar = use_state(|| props.initial_grammar);
    let complexity = use_state(|| "natural");
    let state = use_reducer(|| {
        let mut state = TranslatorState::default();
        state.source = props.initial_source.clone();
        if props.initial_mode != SentenceMode::Translate {
            state.direction = TranslationDirection::ChineseToEnglish;
        }
        state
    });
    let generation = use_mut_ref(|| 0_u64);
    let copy_generation = use_mut_ref(|| 0_u64);
    let configured = ai_client.configuration();
    let on_target = {
        let target = target.clone();
        let state = state.clone();
        let generation = generation.clone();
        Callback::from(move |value: TargetWord| {
            *generation.borrow_mut() += 1;
            target.set(value);
            state.dispatch(TranslatorAction::Clear);
        })
    };
    let on_grammar = {
        let grammar = grammar.clone();
        let state = state.clone();
        let generation = generation.clone();
        Callback::from(move |value: GrammarSelection| {
            *generation.borrow_mut() += 1;
            grammar.set(value);
            state.dispatch(TranslatorAction::Clear);
        })
    };
    let on_complexity = {
        let complexity = complexity.clone();
        let state = state.clone();
        let generation = generation.clone();
        Callback::from(move |value: &'static str| {
            *generation.borrow_mut() += 1;
            complexity.set(value);
            state.dispatch(TranslatorAction::Clear);
        })
    };

    let on_source = {
        let state = state.clone();
        let generation = generation.clone();
        Callback::from(move |event: InputEvent| {
            *generation.borrow_mut() += 1;
            state.dispatch(TranslatorAction::EditSource(
                event.target_unchecked_into::<HtmlTextAreaElement>().value(),
            ));
        })
    };

    let on_direction = {
        let state = state.clone();
        let generation = generation.clone();
        Callback::from(move |direction: TranslationDirection| {
            *generation.borrow_mut() += 1;
            state.dispatch(TranslatorAction::SetDirection(direction));
        })
    };

    let on_translate = {
        let ai_client = ai_client.clone();
        let word_queries = word_queries.clone();
        let courses = courses.clone();
        let state = state.clone();
        let generation = generation.clone();
        let mode = *mode;
        let target = (*target).clone();
        let grammar = *grammar;
        let complexity = *complexity;
        let model_ready = !configured.model.trim().is_empty();
        Callback::from(move |_: ()| {
            if state.busy
                || !model_ready
                || (mode != SentenceMode::Generate && state.source.trim().is_empty())
                || (mode == SentenceMode::Generate && target.hanzi.is_empty() && grammar.all())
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
            let ticket = {
                let mut current = generation.borrow_mut();
                *current += 1;
                *current
            };
            state.dispatch(TranslatorAction::BeginRequest);

            let state = state.clone();
            let generation = generation.clone();
            let word_queries = word_queries.clone();
            let courses = courses.clone();
            let ai_client = ai_client.clone();
            let target = target.clone();
            spawn_local(async move {
                let input = if mode == SentenceMode::Generate {
                    state.dispatch(TranslatorAction::Progress {
                        phase: "Generating example sentence".to_owned(),
                        received_chars: 0,
                    });
                    let chosen = if grammar.all() {
                        None
                    } else {
                        match courses.grammar_catalogue().await {
                            Ok(rows) => {
                                if *generation.borrow() != ticket {
                                    return;
                                }
                                let effective = rows
                                    .into_iter()
                                    .filter(|row| grammar.contains(row.id))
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
                                if *generation.borrow() == ticket {
                                    state.dispatch(TranslatorAction::Fail(error.to_string()));
                                }
                                return;
                            }
                        }
                    };
                    let result = ai_client
                        .generate_sentence(
                            &target.hanzi,
                            &target.pinyin,
                            &target.meaning,
                            complexity,
                            chosen
                                .as_ref()
                                .map(|row| (row.label.as_str(), row.explanation.as_str())),
                        )
                        .await;
                    if *generation.borrow() != ticket {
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
                            if *generation.borrow() == ticket {
                                state.dispatch(TranslatorAction::Progress {
                                    phase: phase.to_owned(),
                                    received_chars,
                                });
                            }
                        },
                    )
                    .await;
                if *generation.borrow() != ticket {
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
                            if *generation.borrow() != ticket {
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
        let generation = generation.clone();
        Callback::from(move |_: MouseEvent| {
            *generation.borrow_mut() += 1;
            state.dispatch(TranslatorAction::Clear);
        })
    };

    let on_copy = {
        let navigator = cap_navigator.clone();
        let copy_generation = copy_generation.clone();
        let state = state.clone();
        let generation = generation.clone();
        Callback::from(move |text: String| {
            let ticket = *generation.borrow();
            let copy_ticket = {
                let mut current = copy_generation.borrow_mut();
                *current = current.wrapping_add(1);
                *current
            };
            let clipboard = navigator.clipboard();
            let state = state.clone();
            let generation = generation.clone();
            let copy_generation = copy_generation.clone();
            state.dispatch(TranslatorAction::CopyStatus("Copying…".to_owned()));
            spawn_local(async move {
                let message = JsFuture::from(clipboard.write_text(&text))
                    .await
                    .map(|_| "Copied translation to clipboard.")
                    .unwrap_or("Clipboard is unavailable or permission denied. Select and copy the translation manually.");
                if *generation.borrow() == ticket && *copy_generation.borrow() == copy_ticket {
                    state.dispatch(TranslatorAction::CopyStatus(message.to_owned()));
                }
            });
        })
    };

    {
        let generation = generation.clone();
        use_effect_with((), move |_| move || *generation.borrow_mut() += 1);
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
            <header class="flex items-center gap-2"><Icon data={IconData::LUCIDE_FILE_TEXT} width="22px" /><h1 class="text-xl font-semibold">{"Sentences"}</h1></header>
            <nav aria-label="Sentence tools" class="grid grid-cols-3 gap-1 rounded-xl border border-line bg-surface p-1">
                {for [(SentenceMode::Translate, "Translate", IconData::LUCIDE_LANGUAGES), (SentenceMode::Generate, "Generate", IconData::LUCIDE_WAND_2), (SentenceMode::Analyse, "Analyse", IconData::LUCIDE_SEARCH)].into_iter().map(|(value, label, icon)| {
                    let mode = mode.clone();
                    let selected = *mode == value;
                    let state = state.clone();
                    let generation = generation.clone();
                    let onclick = Callback::from(move |_: MouseEvent| {
                        if *mode == value { return; }
                        *generation.borrow_mut() += 1;
                        mode.set(value);
                        state.dispatch(TranslatorAction::Clear);
                        state.dispatch(TranslatorAction::SetDirection(if value == SentenceMode::Translate { TranslationDirection::EnglishToChinese } else { TranslationDirection::ChineseToEnglish }));
                    });
                    html! { <button type="button" {onclick} aria-pressed={selected.to_string()} class={classes!("flex", "min-h-10", "items-center", "justify-center", "gap-2", "rounded-lg", "text-sm", if selected { "bg-accent-soft text-ink" } else { "text-muted hover:bg-raised" })}><Icon data={icon} width="17px" />{label}</button> }
                })}
            </nav>
            if *mode == SentenceMode::Generate {
                <GenerationControls target={(*target).clone()} grammar={*grammar} complexity={*complexity} busy={state.busy} model_ready={!configured.model.trim().is_empty()}
                    {on_target} {on_grammar} {on_complexity} on_submit={on_translate.reform(|_: MouseEvent| ())} />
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
            if *mode == SentenceMode::Generate && !state.source.is_empty() && state.result.is_empty() && !state.busy {
                <section class="rounded-xl border border-line bg-surface p-4 space-y-2"><p class="text-xs text-muted">{"Generated sentence (analysis unavailable)"}</p><p lang="zh-Hans" class={cap_preferences.read().exercise_typography().prompt()}>{&state.source}</p></section>
            }
            {translation_error_message}
            {translation_progress_indicator}
            <TranslationResults
                direction={state.direction.clone()}
                source={state.source.clone()}
                result={state.result.clone()}
                analysis={state.analysis.clone()}
                busy={state.busy}
                copy_status={state.copy_status.clone()}
                on_copy={on_copy}
            />
            {translation_analysis_content}
        </section>
    }
}
