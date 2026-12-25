use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_core::Word;
use zipeek_ui::typography::Typography;

use crate::dictionary::PartOfSpeechBadges;
use zipeek_plugin_web::speech::ListenButton;

#[derive(Properties, PartialEq)]
pub struct VocabularyAnswerReviewProps {
    pub word: Word,
    pub correct: bool,
}

#[function_component(VocabularyAnswerReview)]
pub fn vocabulary_answer_review(props: &VocabularyAnswerReviewProps) -> Html {
    let word = &props.word;
    let (icon, color, verdict, label) = if props.correct {
        (
            IconData::LUCIDE_CHECK,
            "text-practice-correct",
            "correct",
            "Correct",
        )
    } else {
        (
            IconData::LUCIDE_X,
            "text-practice-incorrect",
            "incorrect",
            "Incorrect",
        )
    };
    let reading = word
        .pinyin_numeric
        .clone()
        .unwrap_or_else(|| word.pinyin.clone());
    let codes = word
        .part_of_speech
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>();
    html! {
        <section
            class="flex items-start gap-3 rounded-lg border border-line bg-raised/50 p-3 text-left"
            role="status"
            aria-live="polite"
            aria-atomic="true"
            data-practice-feedback=""
            data-practice-feedback-verdict={verdict}
            data-vocabulary-answer-review=""
        >
            <span
                class={classes!("shrink-0", color)}
                title={label}
            >
                <span class="sr-only">{label}</span>
                <Icon
                    data={icon}
                    width="20"
                    height="20"
                />
            </span>
            <div class="min-w-0 flex-1 space-y-1">
                <div class="flex flex-wrap items-baseline gap-x-2">
                    <span
                        class={Typography::Subheading.class()}
                        lang="zh-Hans"
                    >{&word.simplified}</span>
                    <span
                        class="text-muted"
                        lang="zh-Latn-pinyin"
                    >{&word.pinyin}</span>
                </div>
                if let Some(meaning) = word.english.as_deref().filter(|value| !value.trim().is_empty()) {
                    <VocabularyMeanings meaning={meaning.to_owned()} />
                }
                <div class="flex flex-wrap">
                    <PartOfSpeechBadges {codes} />
                </div>
            </div>
            <ListenButton hanzi={word.simplified.clone()} pinyin={Some(AttrValue::from(reading))} compact=true />
        </section>
    }
}

#[derive(Properties, PartialEq)]
pub struct VocabularyMeaningsProps {
    pub meaning: String,
}

#[function_component(VocabularyMeanings)]
pub fn vocabulary_meanings(props: &VocabularyMeaningsProps) -> Html {
    let mut depth = 0usize;
    let mut start = 0;
    let mut meanings = Vec::new();
    for (index, ch) in props.meaning.char_indices() {
        match ch {
            '(' | '[' | '（' => depth += 1,
            ')' | ']' | '）' => depth = depth.saturating_sub(1),
            ';' | '；' if depth == 0 => {
                meanings.push(props.meaning[start..index].trim());
                start = index + ch.len_utf8();
            }
            _ => {}
        }
    }
    meanings.push(props.meaning[start..].trim());
    html! {
        <ul
            data-vocabulary-review-meaning=""
            class="list-disc space-y-1 pl-4 text-sm break-words"
            lang="en"
        >
            {for meanings.into_iter().filter(|meaning| !meaning.is_empty()).map(|meaning| html! {
                <li>{meaning}</li>
            })}
        </ul>
    }
}
