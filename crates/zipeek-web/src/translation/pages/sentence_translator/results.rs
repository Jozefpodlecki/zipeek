use crate::sentence_bank::SaveSentenceButton;
use crate::settings::use_preferences_service;
use std::iter::once;
use zipeek_plugin_web::speech::ListenButton;
use zipeek_ui::button::*;
use zipeek_ui::typography::Typography;

use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_ai_protocol::sentence_analysis::SentenceAnalysis;
use zipeek_core::material::SentenceOrigin;

use super::state::TranslationDirection;

#[derive(Properties, PartialEq)]
pub struct TranslationResultsProps {
    pub direction: TranslationDirection,
    pub origin: SentenceOrigin,
    pub source: String,
    pub result: String,
    pub analysis: Option<SentenceAnalysis>,
    pub busy: bool,
    pub copy_status: String,
    pub on_copy: Callback<String>,
}

#[function_component(TranslationResults)]
pub fn translation_results(props: &TranslationResultsProps) -> Html {
    let typography = use_preferences_service().exercise_typography();
    if props.result.is_empty() && !props.busy {
        return Html::default();
    }

    let chinese = if props.direction == TranslationDirection::ChineseToEnglish {
        &props.source
    } else {
        &props.result
    };
    let pinyin = props
        .analysis
        .as_ref()
        .and_then(|analysis| aligned_pinyin(chinese, analysis));
    let copy_sentence = {
        let on_copy = props.on_copy.clone();
        let chinese = chinese.to_owned();
        Callback::from(move |_: MouseEvent| on_copy.emit(chinese.clone()))
    };
    let heading = if props.direction == TranslationDirection::EnglishToChinese {
        "Chinese translations"
    } else {
        "English translations"
    };
    let alternatives = props
        .analysis
        .as_ref()
        .map_or(&[][..], |analysis| analysis.alternatives.as_slice());
    let variants = once(props.result.as_str())
        .filter(|text| !text.is_empty())
        .chain(alternatives.iter().map(String::as_str));

    let translation_progress_or_result = {
        if props.busy {
            html! { <p
                role="status"
                class={Typography::BodyMuted.class()}
            >
                {"Translating and analysing…"}
            </p> }
        } else {
            html! {
                <ol
                    class="space-y-2"
                >
                    {for variants.enumerate().map(|(index, text)| {
                        let copy = props.on_copy.clone();
                        let value = text.to_owned();
                        let on_copy_translation = Callback::from(move |_| copy.emit(value.clone()));
                        let element_classes_1 = classes!(
                                        "flex",
                                        "items-start",
                                        "gap-3",
                                        "rounded-xl",
                                        "border",
                                        "p-3",
                                        if index == 0 { "border-brand-action bg-raised" } else { "border-line" },
                                    );
                        html! {
                            <li
                                key={index}
                                class={element_classes_1}
                            >
                                <span
                                    class="flex h-7 w-7 shrink-0 items-center justify-center rounded-full bg-surface text-xs font-semibold"
                                >
                                    {index + 1}
                                </span>
                                <p
                                    class={classes!("min-w-0", "flex-1", "whitespace-pre-wrap", "break-words", if props.direction == TranslationDirection::EnglishToChinese { typography.tile() } else { classes!("text-sm", "leading-6") })}
                                >
                                    {text.to_owned()}
                                </p>
                                <IconButton
                                    label={format!("Copy translation {}", index + 1)}
                                    title="Copy translation"
                                    on_click={on_copy_translation}
                                    class="rounded-lg p-2 text-muted hover:bg-raised hover:text-ink"
                                    icon={IconData::LUCIDE_COPY}
                                    width="17px"
                                    height="17px"
                                />
                            </li>
                        }
                    })}
                </ol>
            }
        }
    };

    let alternative_translations = {
        if !alternatives.is_empty() {
            html! {
                <span
                    class={Typography::Caption.class()}
                >
                    {format!("{} alternatives", alternatives.len())}
                </span>
            }
        } else {
            Html::default()
        }
    };
    html! {
        <section
            data-translation-result=""
            aria-live="polite"
            aria-busy={props.busy.to_string()}
            class="min-w-0 rounded-2xl border border-line bg-surface p-4 sm:p-5"
        >
            if !props.busy && !chinese.is_empty() {
                <div
                    class="mb-4 space-y-2 rounded-xl border border-line bg-raised p-4 text-center"
                    data-sentence-bilingual=""
                >
                    <div class="flex flex-wrap items-center justify-center gap-2">
                        <p
                            lang="zh-Hans"
                            class={classes!(typography.prompt(), "font-semibold", "break-words")}
                        >
                            {chinese}
                        </p>
                        <ListenButton hanzi={chinese.to_owned()} compact=true />
                        <Button
                            on_click={copy_sentence}
                            label="Copy Chinese sentence"
                            title="Copy Chinese sentence"
                            class="rounded-lg p-2 text-muted hover:bg-surface"
                        >
                            <Icon
                                data={IconData::LUCIDE_COPY}
                                width="17px"
                            />
                        </Button>
                        <SaveSentenceButton
                            key={format!("{:?}:{chinese}", props.origin)}
                            hanzi={chinese.to_owned()}
                            origin={props.origin}
                        />
                    </div>
                    if let Some(pinyin) = pinyin { <p lang="zh-Latn" class={Typography::BodyMuted.class()}>{pinyin}</p> }
                    <p class={Typography::BodyMuted.class()}>
                        {if props.direction == TranslationDirection::ChineseToEnglish { &props.result } else { &props.source }}
                    </p>
                </div>
            }
            <div
                class="mb-4 flex items-center justify-between gap-2"
            >
                <h2
                    class={Typography::Heading.class()}
                >
                    {heading}
                </h2>
                {alternative_translations}
            </div>
            {translation_progress_or_result}
            <p
                data-translation-copy-status=""
                role="status"
                aria-live="polite"
                class="mt-2 text-xs text-muted"
            >
                {props.copy_status.clone()}
            </p>
        </section>
    }
}

fn aligned_pinyin(chinese: &str, analysis: &SentenceAnalysis) -> Option<String> {
    let characters = chinese.chars().collect::<Vec<_>>();
    let separator =
        |ch: &char| ch.is_whitespace() || "，。！？；：、,.!?;:（）()《》“”‘’".contains(*ch);
    let mut observations = analysis.vocabulary.iter().collect::<Vec<_>>();
    observations.sort_by_key(|word| word.span);
    let mut previous = 0;
    let mut readings = Vec::new();
    for word in observations {
        if word.form_position != 0 { continue; }
        let start = word.span.start() as usize;
        let end = word.span.end() as usize;
        if start < previous
            || end > characters.len()
            || word.pronunciation.as_ref().is_none_or(|value| value.notation_code.as_str() != "pinyin" || value.text.trim().is_empty())
            || !word.span.matches(chinese, &word.surface_text)
            || !characters[previous..start].iter().all(separator)
        {
            return None;
        }
        previous = end;
        readings.push(word.pronunciation.as_ref()?.text.as_str());
    }
    if readings.is_empty() || !characters[previous..].iter().all(separator) {
        return None;
    }
    Some(readings.join(" "))
}
