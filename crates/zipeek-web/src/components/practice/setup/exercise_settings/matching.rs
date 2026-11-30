use yew::prelude::*;

use crate::reducers::practice_setup_flow::PracticeSetupAction;
use zipeek_exercises::practice_draft::PracticeDraft;

use super::super::format_settings::PracticeFormatSettings;

#[derive(Properties, PartialEq)]
pub(super) struct MatchingSettingsProps {
    pub draft: PracticeDraft,
    pub family: &'static str,
    pub pair_count: u8,
    pub show_pinyin: bool,
    pub play_hanzi_audio: bool,
    pub on_action: Callback<PracticeSetupAction>,
}

#[function_component(MatchingSettings)]
pub(super) fn matching_settings(props: &MatchingSettingsProps) -> Html {
    let on_toggle = {
        let on_action = props.on_action.clone();
        Callback::from(move |variant| {
            on_action.emit(PracticeSetupAction::ToggleFormat(variant));
        })
    };
    let on_order = {
        let on_action = props.on_action.clone();
        Callback::from(move |order| {
            on_action.emit(PracticeSetupAction::SetMatchingColumnOrder(order));
        })
    };
    let on_pairs = {
        let on_action = props.on_action.clone();
        Callback::from(move |count| {
            on_action.emit(PracticeSetupAction::SetMatchingPairs(count));
        })
    };
    let on_pinyin = {
        let on_action = props.on_action.clone();
        Callback::from(move |enabled: bool| {
            on_action.emit(PracticeSetupAction::SetMatchingShowPinyin(enabled))
        })
    };
    let on_audio = {
        let on_action = props.on_action.clone();
        Callback::from(move |event: Event| {
            let input: web_sys::HtmlInputElement = event.target_unchecked_into();
            on_action.emit(PracticeSetupAction::SetMatchingPlayHanziAudio(input.checked()));
        })
    };
    html! { <div class="space-y-3">
        {if props.family == "matching" { html! {
            <fieldset class="space-y-2 rounded-xl border border-line bg-surface p-3" data-matching-pinyin="">
                <legend class="font-semibold">{"Pinyin under Hanzi"}</legend>
                <div class="flex flex-wrap gap-2">
                    {for [(true, "Show"), (false, "Hide")].into_iter().map(|(value, name)| {
                        let callback = on_pinyin.clone();
                        let choose = Callback::from(move |_: MouseEvent| callback.emit(value));
                        html! { <button type="button" key={name} onclick={choose} aria-pressed={(props.show_pinyin == value).to_string()}
                            class={classes!("rounded-lg", "border-2", "px-3", "py-1.5", if props.show_pinyin == value {"border-brand-action bg-accent-soft"} else {"border-line hover:bg-raised"})}>{name}</button> }
                    })}
                </div>
            </fieldset>
        }} else { Html::default() }}
        {if props.family == "matching" { html! {
            <label class="flex items-center gap-3 rounded-xl border border-line bg-surface px-3 py-2 text-sm font-medium text-ink" data-matching-hanzi-audio="">
                <input type="checkbox" checked={props.play_hanzi_audio} onchange={on_audio}
                    class="size-5 accent-brand-action" />
                <span>{"Play audio on Hanzi click"}</span>
            </label>
        }} else { Html::default() }}
        <PracticeFormatSettings
            draft={props.draft.clone()}
            family={props.family.to_owned()}
            on_toggle={on_toggle}
            on_column_order={on_order}
            pair_count={props.pair_count}
            on_pair_count={on_pairs}
        />
        </div>
    }
}
