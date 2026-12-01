use yew::prelude::*;
use yew_icons::{Icon, IconData};

#[derive(Properties, PartialEq)]
pub(super) struct SentencePromptProps {
    pub source: String,
    pub source_is_chinese: bool,
    pub pinyin: String,
    pub audio_enabled: bool,
    pub on_play_audio: Callback<MouseEvent>,
}

#[function_component(SentencePrompt)]
pub(super) fn sentence_prompt(props: &SentencePromptProps) -> Html {
    html! {
        <div class="rounded-xl border border-line p-5" data-generated-translation-prompt="">
            <div class="flex items-start gap-3">
            <p
                class="min-w-0 flex-1 text-xl font-semibold leading-relaxed"
                data-generated-translation-source=""
                lang={if props.source_is_chinese { "zh-Hans" } else { "en" }}
            >{&props.source}</p>
            {if props.audio_enabled {
                html! { <button type="button" class="inline-flex size-10 shrink-0 items-center justify-center rounded-lg border border-line text-ui-secondary hover:bg-raised hover:text-ink" aria-label="Play Chinese sentence audio" title="Play Chinese sentence audio" onclick={props.on_play_audio.clone()}>
                    <Icon data={IconData::LUCIDE_VOLUME_2} width="18px" height="18px" />
                </button> }
            } else { Html::default() }}
            </div>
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
