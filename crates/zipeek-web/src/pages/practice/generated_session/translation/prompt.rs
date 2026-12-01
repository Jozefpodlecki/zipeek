use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub(super) struct SentencePromptProps {
    pub source: String,
    pub source_is_chinese: bool,
    pub pinyin: String,
}

#[function_component(SentencePrompt)]
pub(super) fn sentence_prompt(props: &SentencePromptProps) -> Html {
    html! {
        <div class="rounded-xl border border-line p-5" data-generated-translation-prompt="">
            <p
                class="text-xl font-semibold leading-relaxed"
                data-generated-translation-source=""
                lang={if props.source_is_chinese { "zh-Hans" } else { "en" }}
            >{&props.source}</p>
            {if props.source_is_chinese && !props.pinyin.is_empty() {
                html! {
                    <p class="mt-2 text-sm text-muted" lang="zh-Latn" data-generated-translation-pinyin="">
                        {&props.pinyin}
                    </p>
                }
            } else {
                Html::default()
            }}
        </div>
    }
}
