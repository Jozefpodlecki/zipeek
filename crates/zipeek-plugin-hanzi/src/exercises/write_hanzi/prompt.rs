use yew::prelude::*;
use zipeek_core::Word;
use zipeek_ui::typography::Typography;

use zipeek_application::practice::WriteHanziOptions;
use zipeek_plugin_web::speech::ListenButton;

#[derive(Properties, PartialEq)]
pub struct WritingPromptProps {
    pub word: Word,
    pub options: WriteHanziOptions,
    pub source_index: usize,
}

#[function_component(WritingPrompt)]
pub fn writing_prompt(props: &WritingPromptProps) -> Html {
    let word = &props.word;
    html! {
        <header
            class="min-w-0 space-y-2 text-center"
            data-writing-word-prompt=""
        >
            <div class="flex flex-wrap items-center justify-center gap-2">
                <p
                    class="font-bold break-words text-[clamp(2rem,5vw,4rem)] leading-tight"
                    lang="zh-Hans"
                >
                    {for word.simplified.chars().enumerate().map(|(index, character)| html! {
                        <span
                            class={if word.simplified.chars().count() == 1 { "text-ink" } else if index == props.source_index { "text-accent" } else { "text-muted" }}
                            data-writing-active-character={if index == props.source_index { Some(character.to_string()) } else { None }}
                        >
                            {character.to_string()}
                        </span>
                    })}
                </p>
                if props.options.playable_audio {
                    <ListenButton hanzi={word.simplified.clone()} compact=true />
                }
            </div>
            if props.options.show_pinyin && !word.pinyin.trim().is_empty() {
                <p
                    lang="zh-Latn"
                    class="text-lg font-medium text-accent break-words"
                    data-writing-pinyin=""
                >{word.pinyin.clone()}</p>
            }
            if props.options.show_meaning {
                if let Some(meaning) = word.english.as_deref().filter(|meaning| !meaning.trim().is_empty()) {
                    <div
                        class="space-y-1 text-base text-muted break-words"
                        data-writing-meaning=""
                    >
                        {for meaning.split(';').map(str::trim).filter(|part| !part.is_empty()).map(|part| html! {
                            <p>
                                {part.to_owned()}
                            </p>
                        })}
                    </div>
                } else {
                    <p
                        class={Typography::BodyMuted.class()}
                        data-writing-meaning-unavailable=""
                    >{"Meaning unavailable"}</p>
                }
            }
            <span
                class="sr-only"
                aria-live="polite"
            >{format!("Write {}", word.simplified.chars().nth(props.source_index).unwrap_or_default())}</span>
        </header>
    }
}
