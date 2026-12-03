use yew::prelude::*;
use crate::practice::session_ui::sentence_presentation::SentencePrompt as SharedPrompt;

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
    html! { <SharedPrompt source={props.source.clone()} source_is_chinese={props.source_is_chinese} pinyin={props.pinyin.clone()}
        audio={props.audio_enabled.then(|| props.on_play_audio.clone())} translation=true /> }
}
