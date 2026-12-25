use crate::dictionary::DictionaryEntrySummary;
use yew::prelude::*;
use zipeek_core::HskLevel;
use zipeek_ui::typography::Typography;

#[derive(Properties, PartialEq)]
pub struct MetadataProps {
    pub entry: DictionaryEntrySummary,
    pub show_kind: bool,
}

#[function_component(SpotlightMetadata)]
pub fn spotlight_metadata(props: &MetadataProps) -> Html {
    let word = &props.entry.word;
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
            if props.show_kind {
                <span
                    data-discovery-entry-kind={props.entry.kind.clone()}
                    data-discovery-expression-subtype={props.entry.expression_subtype.clone().unwrap_or_default()}
                    class="text-xs capitalize text-muted"
                >{props.entry.kind.replace('_', " ")}</span>
                if let Some(subtype) = &props.entry.expression_subtype {
                    <span class={Typography::Caption.class()}>{match subtype.as_str() {
                        "chengyu" => "成语", "yanyu" => "谚语", "xiehouyu" => "歇后语", "guanyongyu" => "惯用语", "suyu" => "俗语", other => other,
                    }}</span>
                }
            }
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
