use yew::prelude::*;
use zipeek_core::{HskLevel, Word};

#[derive(Properties, PartialEq)]
pub(super) struct MetadataProps {
    pub word: Word,
}

#[function_component(SpotlightMetadata)]
pub(super) fn spotlight_metadata(props: &MetadataProps) -> Html {
    let word = &props.word;
    let hsk2_word_level = {
        if let Some(level) = word.hsk2_level {
            html! {
            <span
                class="rounded-full border border-line bg-raised px-2.5 py-1 text-xs font-medium"
            >
                {HskLevel::Hsk2(level).badge_label()}
            </span>}
        } else {
            Html::default()
        }
    };
    let hsk3_word_level = {
        if let Some(level) = word.hsk3_level {
            html! {
            <span
                class="rounded-full border border-line bg-raised px-2.5 py-1 text-xs font-medium"
            >
                {HskLevel::Hsk3(level).badge_label()}
            </span>}
        } else {
            Html::default()
        }
    };
    html! {
        <div
            class="mt-1 flex flex-wrap items-center justify-center gap-1.5"
            data-word-metadata=""
        >
            {hsk3_word_level}
            {hsk2_word_level}
            {for word.part_of_speech.iter().map(|pos| html! {
                <span
                    class="rounded-full border border-line bg-raised px-2.5 py-1 text-xs font-medium"
                >
                    {pos.as_str().replace('_', " ")}
                </span>})}
        </div>
    }
}
