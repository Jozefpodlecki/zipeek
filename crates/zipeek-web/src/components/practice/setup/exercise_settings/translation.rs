use yew::prelude::*;
use web_sys::HtmlInputElement;
use zipeek_exercises::practice_draft::TranslationDirection;

use crate::reducers::practice_setup_flow::PracticeSetupAction;

#[derive(Properties, PartialEq)]
pub(super) struct TranslationSettingsProps {
    pub direction: TranslationDirection,
    pub show_pinyin: bool,
    pub highlight_boundary_words: bool,
    pub play_source_audio: bool,
    pub on_action: Callback<PracticeSetupAction>,
}

#[function_component(TranslationSettings)]
pub(super) fn translation_settings(props: &TranslationSettingsProps) -> Html {
    let on_pinyin = {
        let on_action = props.on_action.clone();
        Callback::from(move |event: Event| {
            let input: HtmlInputElement = event.target_unchecked_into();
            on_action.emit(PracticeSetupAction::SetTranslationShowPinyin(input.checked()));
        })
    };
    let on_boundary = {
        let on_action = props.on_action.clone();
        Callback::from(move |event: Event| {
            let input: HtmlInputElement = event.target_unchecked_into();
            on_action.emit(PracticeSetupAction::SetTranslationHighlightBoundaryWords(input.checked()));
        })
    };
    let on_audio = {
        let on_action = props.on_action.clone();
        Callback::from(move |event: Event| {
            let input: HtmlInputElement = event.target_unchecked_into();
            on_action.emit(PracticeSetupAction::SetTranslationPlaySourceAudio(input.checked()));
        })
    };
    html! {
        <section role="tabpanel" data-translation-setup="" class="rounded-2xl border border-line bg-surface p-5">
            <fieldset data-translation-direction-setup="" class="space-y-2">
                <legend class="mb-2 text-sm font-semibold text-ink">{"Translation direction"}</legend>
                <div class="inline-flex max-w-full flex-wrap gap-1 rounded-xl border border-line bg-raised p-1">
                    {for [
                        (TranslationDirection::Mixed, "Mixed"),
                        (TranslationDirection::ChineseToEnglish, "Chinese → English"),
                        (TranslationDirection::EnglishToChinese, "English → Chinese"),
                    ].into_iter().map(|(direction, label)| {
                        let selected = props.direction == direction;
                        let on_action = props.on_action.clone();
                        let on_click = Callback::from(move |_| {
                            on_action.emit(PracticeSetupAction::SetTranslationDirection(direction));
                        });
                        html! {
                            <button type="button" key={label} aria-pressed={selected.to_string()}
                                data-translation-direction={match direction {
                                    TranslationDirection::Mixed => "mixed",
                                    TranslationDirection::ChineseToEnglish => "zh-to-en",
                                    TranslationDirection::EnglishToChinese => "en-to-zh",
                                }}
                                class={classes!("min-h-10", "rounded-lg", "px-3", "text-sm", "font-medium", "transition-colors",
                                    if selected { "bg-brand-action text-white" } else { "text-ui-secondary hover:bg-surface hover:text-ink" })}
                                onclick={on_click}>{label}</button>
                        }
                    })}
                </div>
            </fieldset>
            <div class="mt-5 flex flex-col items-start gap-2">
                <label class="inline-flex min-h-10 cursor-pointer items-center gap-3 text-sm text-ink">
                    <input type="checkbox" class="size-5 shrink-0 accent-brand-action" checked={props.show_pinyin} onchange={on_pinyin}/>
                    <span>{"Show pinyin beneath Chinese source sentences"}</span>
                </label>
                <label class="inline-flex min-h-10 cursor-pointer items-center gap-3 text-sm text-ink">
                    <input type="checkbox" class="size-5 shrink-0 accent-brand-action" checked={props.highlight_boundary_words} onchange={on_boundary}/>
                    <span>{"Highlight first and last words"}</span>
                </label>
                <label class="inline-flex min-h-10 cursor-pointer items-center gap-3 text-sm text-ink">
                    <input type="checkbox" class="size-5 shrink-0 accent-brand-action" checked={props.play_source_audio} onchange={on_audio}/>
                    <span>{"Enable audio playback for Chinese source sentences"}</span>
                </label>
            </div>
        </section>
    }
}
