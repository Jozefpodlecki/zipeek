use yew::prelude::*;
use zipeek_core::material::SentenceAnalysis;
use zipeek_ui::typography::Typography;

use zipeek_plugin_web::speech::ListenButton;

#[derive(Properties, PartialEq)]
pub struct DetailsProps {
    pub hanzi: String,
    pub pinyin: String,
    pub explanation: String,
    pub analysis: SentenceAnalysis,
}

#[function_component(SentenceDetails)]
pub fn sentence_details(props: &DetailsProps) -> Html {
    html! {
        <div class="min-w-0 space-y-3" data-sentence-bank-details="">
            <div class="flex items-center gap-2">
                <p lang="zh-Hans" class="min-w-0 flex-1 break-words text-2xl font-semibold">{&props.hanzi}</p>
                <ListenButton hanzi={props.hanzi.clone()} compact=true />
            </div>
            <p lang="zh-Latn" class={Typography::BodyMuted.class()}>{&props.pinyin}</p>
            <p>{&props.analysis.translation}</p>
            <p class={Typography::BodyMuted.class()}>{&props.explanation}</p>
            if !props.analysis.vocabulary.is_empty() {
                <section class="space-y-2 border-t border-line pt-3">
                    <h3 class={Typography::Heading.class()}>{"Vocabulary"}</h3>
                    {for props.analysis.vocabulary.iter().map(|word| html! {
                        <div key={word.hanzi.clone()} class="flex flex-wrap items-baseline gap-x-2 text-sm">
                            <span lang="zh-Hans" class={Typography::Heading.class()}>{&word.hanzi}</span>
                            <span lang="zh-Latn" class="text-muted">{&word.pinyin}</span>
                            <span>{&word.meaning}</span>
                        </div>
                    })}
                </section>
            }
            if !props.analysis.grammar.is_empty() {
                <section class="space-y-2 border-t border-line pt-3">
                    <h3 class={Typography::Heading.class()}>{"Grammar"}</h3>
                    {for props.analysis.grammar.iter().map(|item| html! {
                        <div class="space-y-1 text-sm">
                            <p class={Typography::Heading.class()}>{&item.pattern}</p>
                            <p lang="zh-Hans" class="text-muted">{&item.example_fragment}</p>
                            <p>{&item.explanation}</p>
                        </div>
                    })}
                </section>
            }
        </div>
    }
}
