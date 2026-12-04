use web_sys::KeyboardEvent;
use yew::prelude::*;
use yew_icons::{Icon, IconData};

use super::super::{SOURCE_LIMIT, state::TranslationDirection};

#[derive(Properties, PartialEq)]
pub struct TranslationSentenceInputProps {
    pub direction: TranslationDirection,
    pub analyse_only: bool,
    pub source: String,
    pub on_source: Callback<InputEvent>,
    pub on_keydown: Callback<KeyboardEvent>,
    pub on_clear: Callback<MouseEvent>,
}

#[function_component(TranslationSentenceInput)]
pub fn translation_sentence_input(props: &TranslationSentenceInputProps) -> Html {
    let count = props.source.encode_utf16().count();
    let near_limit = count >= SOURCE_LIMIT * 9 / 10;
    let chinese = props.direction == TranslationDirection::ChineseToEnglish;
    html! {
        <div class="relative">
            <textarea id="translate-sentence-input"
                aria-label={if props.analyse_only { "Chinese sentence to analyse" } else if chinese { "Chinese source sentence" } else { "English source sentence" }}
                aria-describedby={near_limit.then_some("sentence-limit-status")}
                data-translation-source="" rows="4" maxlength={SOURCE_LIMIT.to_string()}
                value={props.source.clone()} oninput={props.on_source.clone()} onkeydown={props.on_keydown.clone()}
                placeholder={if chinese { "请输入中文句子…" } else { "Enter an English sentence…" }}
                class={classes!("w-full", "min-w-0", "resize-y", "rounded-xl", "border", "bg-raised", "p-3", "pr-12", "text-base", "text-ink", "focus-visible:outline-1", "focus-visible:outline-brand-action", if count >= SOURCE_LIMIT { "border-red-500" } else if near_limit { "border-amber-500" } else { "border-line" })} />
            if !props.source.is_empty() {
                <button type="button" aria-label="Clear sentence" title="Clear sentence" onclick={props.on_clear.clone()}
                    class="absolute right-2 top-2 inline-flex size-9 items-center justify-center rounded-lg text-muted hover:bg-raised hover:text-ink">
                    <Icon data={IconData::LUCIDE_X} width="17px" height="17px" />
                </button>
            }
            if near_limit {
                <p id="sentence-limit-status" role="status" class="text-right text-xs tabular-nums text-muted">{format!("{} characters remaining", SOURCE_LIMIT.saturating_sub(count))}</p>
            }
        </div>
    }
}
