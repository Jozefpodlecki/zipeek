use zipeek_ai_protocol::sentence_analysis::mandarin::translation_text;
use std::slice::from_ref;
use yew::prelude::*;
use zipeek_ai_protocol::sentence_analysis::SentenceAnalysis;
use zipeek_ai_protocol::sentence_insights::*;
use crate::courses::{use_material_repository, CatalogueGrammarMatch, GrammarMatchKind};
use std::{cell::Cell, rc::Rc};
use wasm_bindgen_futures::spawn_local;
use zipeek_ui::layout::*;
use zipeek_ui::typography::Typography;

use super::state::TranslationDirection;
use crate::dictionary::VerifiedVocabulary;

#[derive(Properties, PartialEq)]
pub struct TranslatorInsightsProps {
    pub direction: TranslationDirection,
    pub source: String,
    pub analysis: SentenceAnalysis,
    pub verified: Option<Result<Vec<VerifiedVocabulary>, String>>,
}

#[function_component(TranslatorInsights)]
pub fn translator_insights(props: &TranslatorInsightsProps) -> Html {
    let analysis = &props.analysis;
    let translated = translation_text(analysis, props.direction.code());
    let chinese = if props.direction == TranslationDirection::ChineseToEnglish {
        props.source.as_str()
    } else {
        translated.as_ref().copied().unwrap_or_default()
    };
    let repository = use_material_repository();
    let findings = use_state(|| None::<(String, Result<Vec<CatalogueGrammarMatch>, String>)>);
    {
        let findings = findings.clone();
        use_effect_with((repository, chinese.to_owned()), move |(repository, source)| {
            let cancelled = Rc::new(Cell::new(false));
            let task_cancelled = cancelled.clone();
            let repository = repository.clone();
            let source = source.clone();
            spawn_local(async move {
                let result = repository.match_catalogue_grammar(&source).await.map_err(|error| error.to_string());
                if !task_cancelled.get() {
                    findings.set(Some((source, result)));
                }
            });
            move || cancelled.set(true)
        });
    }
    if translated.is_err() {
        return html! { <p role="status">{"Requested translation is unavailable."}</p> };
    }
    let coverage = lexical_coverage(analysis, props.verified.as_ref());

    let vocabulary_insights_content = {
        if analysis.vocabulary.is_empty() {
            html! { <p
                class={Typography::BodyMuted.class()}
            >
                {"No vocabulary observations returned."}
            </p> }
        } else {
            html! {
                            <div
                                class={GridStyle::CompactTwoColumns.class()}
                            >
                                {for analysis.vocabulary.iter().enumerate().map(|(index, word)| {
                                    let matched = props.verified.as_ref()
                                        .and_then(|result| result.as_ref().ok())
                                        .and_then(|items| items.get(index))
                                        .filter(|item| item.observation == *word)
                                        .and_then(|item| item.dictionary.as_ref());
                                                            let matched_dictionary_entry = {if let Some(entry) = matched {
                                                html! {
                                                    <p
                                                        data-dictionary-verified="true"
                                                        class="mt-2 text-xs text-muted"
                                                    >
                                                        {format!("Dictionary verified · {}", entry.english.as_deref().unwrap_or("No definition"))}
                                                    </p>
                                                }
                                            } else {
                                                html! { <p
                                                    class="mt-2 text-xs text-muted"
                                                >
                                                    {"AI suggestion · not dictionary verified"}
                                                </p> }
                                            }};
            html! {
                                        <div
                                            data-vocabulary-observation={word.surface_text.clone()}
                                            data-span-start={word.span.start().to_string()}
                                            data-span-end={word.span.end().to_string()}
                                            class="rounded-xl border border-line bg-raised p-3"
                                        >
                                            <div
                                                class="flex flex-wrap items-baseline gap-2"
                                            >
                                                <strong>
                                                    {word.surface_text.clone()}
                                                </strong>
                                                <span
                                                    class={Typography::Caption.class()}
                                                >
                                                    {word.pronunciation.as_ref().map(|value| value.text.clone())}
                                                </span>
                                            </div>
                                            <p
                                                class="mt-1 text-sm"
                                            >
                                                {word.meaning.as_ref().map(|value| value.text.clone())}
                                            </p>
                                            {matched_dictionary_entry}
                                        </div>
                                    }
                                })}
                            </div>
                        }
        }
    };
    let catalogue_matches = findings.as_ref().filter(|(source, _)| source == chinese)
        .and_then(|(_, result)| result.as_ref().ok()).map(Vec::as_slice).unwrap_or_default();
    let catalogue_error = findings.as_ref().filter(|(source, _)| source == chinese)
        .and_then(|(_, result)| result.as_ref().err());
    let grammar_insights = {
        if analysis.grammar.is_empty() && catalogue_matches.is_empty() && catalogue_error.is_none() {
            Html::default()
        } else {
            html! {
                <div
                    class="mt-4 space-y-3 border-t border-line pt-4"
                >
                    <h3
                        class={Typography::SmallHeading.class()}
                    >
                        {"Language structures"}
                    </h3>
                    if let Some(error) = catalogue_error {
                        <p
                            role="status"
                            class={Typography::Caption.class()}
                        >{format!("Grammar catalogue unavailable: {error}")}</p>
                    }
                    {for catalogue_matches.iter().map(|finding| {
                        let provenance = match finding.kind {
                            GrammarMatchKind::ExactCatalogueExample => "Catalogue example",
                            GrammarMatchKind::MarkerSequenceCandidate => "Possible catalogue pattern",
                        };
                        html! {
                            <div
                                class="rounded-lg border border-line bg-raised p-3"
                                data-grammar-catalogue-pattern={finding.pattern_id.to_string()}
                            >
                                <div class="flex flex-wrap items-center justify-between gap-2">
                                    <strong class="text-sm">{finding.label.clone()}</strong>
                                    <span class={Typography::Caption.class()}>{provenance}</span>
                                </div>
                                <p class="mt-1 text-sm text-muted">
                                    {chinese.get(finding.span.clone()).unwrap_or_default()}
                                </p>
                            </div>
                        }
                    })}
                    {for analysis.grammar.iter().map(|item| html! {
                        <div
                            class="rounded-lg bg-raised p-3"
                        >
                            <div
                                class="flex flex-wrap items-center justify-between gap-2"
                            >
                                <strong
                                    class="text-sm"
                                >
                                    {item.pattern.clone()}
                                </strong>
                                <span
                                    data-grammar-family=""
                                    class={Typography::Caption.class()}
                                >
                                    {{
                                        let matches = grammar_evidence_set(chinese, from_ref(item));
                                        let families = matches.families();
                                        if families.is_empty() { "Other structure (AI identified)".to_owned() }
                                        else { families.iter().map(|family| family.label()).collect::<Vec<_>>().join(" · ") }
                                    }}
                                </span>
                            </div>
                            <p
                                class="mt-1 text-sm text-muted"
                            >
                                {item.explanation.text.clone()}
                            </p>
                            <p
                                class="mt-1 text-sm"
                            >
                                {item.example_fragment.clone()}
                            </p>
                        </div>
                    })}
                </div>
            }
        }
    };

    let translation_nuance_content = {
        if analysis.nuance.is_empty() && analysis.notes.is_empty() {
            html! { <p
                class={Typography::BodyMuted.class()}
            >
                {"No additional nuance returned."}
            </p> }
        } else {
            html! {
                <ul
                    class="space-y-3 text-sm leading-6"
                >
                    {for analysis.nuance.iter().chain(analysis.notes.iter()).map(|note| html! {
                        <li
                            class="flex gap-2"
                        >
                            <span
                                aria-hidden="true"
                                class="text-brand-action"
                            >
                                {"•"}
                            </span>
                            <span>
                                {note.clone()}
                            </span>
                        </li>
                    })}
                </ul>
            }
        }
    };
    let translation_verification_error = if let Some(Err(error)) = &props.verified {
        html! {
            <p
                role="status"
                class="mt-2 text-xs text-muted"
            >
                {format!("Dictionary verification unavailable: {error}")}
            </p>
        }
    } else {
        Html::default()
    };
    let proficiency_badges = html! {
        <>{for analysis.proficiency.iter().map(|item| html! {
            <span class="rounded-lg border border-line px-3 py-2 text-sm">{format!("{} {}", item.framework_code, item.level_code)}</span>
        })}</>
    };
    html! {
        <div
            data-sentence-analysis=""
            class="grid min-w-0 gap-4 lg:grid-cols-2"
        >
            <section
                class="min-w-0 rounded-2xl border border-line bg-surface p-5"
            >
                <h2
                    class="mb-4 font-semibold"
                >
                    {"Analysis"}
                </h2>
                <div
                    class={FlowStyle::WrappingRow.class()}
                >
                    {for analysis.features.iter().map(|feature| html! {
                        <span
                            key={feature.clone()}
                            class="rounded-lg border border-line bg-raised px-3 py-2 text-sm"
                        >
                            {feature.clone()}
                        </span>
                    })}
                    {proficiency_badges}
                </div>
                <p
                    class="mt-4 text-sm text-muted"
                >
                    {analysis.rationale.clone()}
                </p>
                <p
                    class="mt-2 text-xs text-muted"
                >
                    {"Difficulty and language features are AI estimates, not verified classifications."}
                </p>
                {grammar_insights}
            </section>
            <section
                class="min-w-0 rounded-2xl border border-line bg-surface p-5"
            >
                <h2
                    class="mb-4 font-semibold"
                >
                    {"Meaning & nuance"}
                </h2>
                {translation_nuance_content}
            </section>
            <section
                class="min-w-0 rounded-2xl border border-line bg-surface p-5 lg:col-span-2"
            >
                <h2
                    class="mb-4 font-semibold"
                >
                    {"Key vocabulary"}
                </h2>
                {vocabulary_insights_content}
                <p
                    data-lexical-coverage=""
                    class="mt-4 text-xs text-muted"
                >
                    {format!("{} of {} AI suggestions matched the dictionary · {} HSK-tagged · {} ambiguous",
                        coverage.matched, coverage.observed, coverage.hsk_tagged, coverage.ambiguous)}
                </p>
                <p
                    class="mt-1 text-xs text-muted"
                >
                    {coverage.scope_note()}
                </p>
                {translation_verification_error}
            </section>
        </div>
    }
}

fn lexical_coverage(
    analysis: &SentenceAnalysis,
    verified: Option<&Result<Vec<VerifiedVocabulary>, String>>,
) -> LexicalCoverage {
    let found = verified.and_then(|result| result.as_ref().ok());
    LexicalCoverage {
        observed: analysis.vocabulary.len(),
        matched: found.map_or(0, |items| {
            items
                .iter()
                .filter(|item| item.dictionary.is_some())
                .count()
        }),
        hsk_tagged: found.map_or(0, |items| {
            items
                .iter()
                .filter(|item| {
                    item.dictionary
                        .as_ref()
                        .is_some_and(|word| word.hsk2_level.is_some() || word.hsk3_level.is_some())
                })
                .count()
        }),
        ambiguous: found.map_or(0, |items| {
            items.iter().filter(|item| item.alternatives > 0).count()
        }),
        highest_verified_hsk3: found.and_then(|items| {
            items
                .iter()
                .filter_map(|item| item.dictionary.as_ref().and_then(|word| word.hsk3_level))
                .max()
        }),
    }
}
