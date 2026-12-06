use super::widgets::{
    ConfigLayout, ConfigOptionGroup, ConfigPanel, ConfigRadio, ConfigSection, ConfigSwitch,
    PanelMarker, RadioMarker, SwitchMarker,
};
use crate::practice::options::StrokeAssistance;
use crate::practice::options::WriteHanziOptions;
use crate::practice::options::WritingGuidance;
use crate::practice::state::setup_flow::PracticeSetupAction;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct WritingSettingsProps {
    pub options: WriteHanziOptions,
    pub on_action: Callback<PracticeSetupAction>,
}

#[function_component(WritingSettings)]
pub fn writing_settings(props: &WritingSettingsProps) -> Html {
    use zipeek_pedagogy::writing::{PrefillAmount, WritingCharacterPolicy, WritingMode};
    let on_mode = props.on_action.reform(PracticeSetupAction::SetWritingMode);
    let on_prefill = props
        .on_action
        .reform(PracticeSetupAction::SetWritingPrefill);
    let on_policy = props
        .on_action
        .reform(PracticeSetupAction::SetWritingCharacterPolicy);
    let on_guidance = props
        .on_action
        .reform(PracticeSetupAction::SetWritingGuidance);
    let on_assistance = props
        .on_action
        .reform(PracticeSetupAction::SetWritingAssistance);
    let on_animation = props
        .on_action
        .reform(PracticeSetupAction::SetWritingAnimation);
    let on_pinyin = props
        .on_action
        .reform(PracticeSetupAction::SetWritingPinyin);
    let on_meaning = props
        .on_action
        .reform(PracticeSetupAction::SetWritingMeaning);
    let on_audio = props.on_action.reform(PracticeSetupAction::SetWritingAudio);
    let selected_key = match props.options.guidance {
        WritingGuidance::None => "none",
        WritingGuidance::StartCue => "start",
        WritingGuidance::FullGuide => "full",
    };
    html! {
        <ConfigPanel marker={PanelMarker::Writing}>
            <ConfigSection label="Characters">
                <ConfigOptionGroup layout={ConfigLayout::Cards}>
                    {for [("skip-trivial", WritingCharacterPolicy::SkipTrivial, "Skip trivial", "Skip basic forms such as 一, 二 and 十"),
                        ("include-all", WritingCharacterPolicy::IncludeAll, "All characters", "Practise every Hanzi in the word")].into_iter().map(|(id, value, label, description)| {
                        let on_select = on_policy.reform(move |()| value);
                        html! { <ConfigRadio key={id} name="write-hanzi-character-policy" id={id} label={label} description={description}
                            checked={props.options.character_policy == value} marker={RadioMarker::WritingCharacterPolicy} {on_select} /> }
                    })}
                </ConfigOptionGroup>
            </ConfigSection>
            <ConfigSection label="Writing mode">
                <ConfigOptionGroup layout={ConfigLayout::Cards}>
                    {for [("full", WritingMode::Full, "Complete character"), ("remaining", WritingMode::Remaining, "Remaining strokes"), ("mixed", WritingMode::Mixed, "Mixed")].into_iter().map(|(id, value, label)| {
                        let on_select = on_mode.reform(move |()| value);
                        html! { <ConfigRadio key={id} name="write-hanzi-mode" id={id} label={label} checked={props.options.mode == value} marker={RadioMarker::WritingMode} {on_select}/> }
                    })}
                </ConfigOptionGroup>
            </ConfigSection>
            if props.options.mode != WritingMode::Full {
                <ConfigSection label="Pre-drawn strokes">
                    <ConfigOptionGroup layout={ConfigLayout::Segments}>
                        {for [("quarter", PrefillAmount::Quarter, "25%"), ("half", PrefillAmount::Half, "50%"), ("three-quarters", PrefillAmount::ThreeQuarters, "75%"), ("random", PrefillAmount::Random, "Random")].into_iter().map(|(id, value, label)| {
                            let on_select = on_prefill.reform(move |()| value);
                            html! { <ConfigRadio key={id} name="write-hanzi-prefill" id={id} label={label} checked={props.options.prefill == value} marker={RadioMarker::WritingPrefill} compact={true} {on_select}/> }
                        })}
                    </ConfigOptionGroup>
                </ConfigSection>
            }
            <div data-writing-guidance={selected_key}>
                <ConfigSection label="Guidance">
                    <ConfigOptionGroup layout={ConfigLayout::Cards}>
                        {for [("none", WritingGuidance::None, "None", "Write without stroke hints"),
                            ("start", WritingGuidance::StartCue, "Stroke hint", "Preview the next stroke direction, with more help after mistakes"),
                            ("full", WritingGuidance::FullGuide, "Full guide", "Show the next stroke outline and starting point")].into_iter().map(|(id, value, label, description)| {
                            let on_select = on_guidance.reform(move |()| value);
                            html! { <ConfigRadio key={id} name="write-hanzi-guidance" id={id} label={label} description={description}
                                checked={props.options.guidance == value} marker={RadioMarker::WritingGuidance} {on_select} /> }
                        })}
                    </ConfigOptionGroup>
                </ConfigSection>
            </div>
            <ConfigSwitch label="Enable stroke-order animation" description="Show the Watch control while practising"
                checked={props.options.animation} marker={SwitchMarker::WritingAnimation} on_change={on_animation} />
            <div data-writing-assistance="">
                <ConfigSection label="Help after mistakes" description="After repeated unsuccessful attempts, demonstrate and complete only the current stroke. Assisted strokes are counted separately.">
                    <ConfigOptionGroup layout={ConfigLayout::Segments}>
                        {for [("three", StrokeAssistance::AfterThree, "After 3 mistakes"), ("five", StrokeAssistance::AfterFive, "After 5 mistakes"), ("off", StrokeAssistance::Off, "Never advance automatically")].into_iter().map(|(id, value, label)| {
                            let on_select = on_assistance.reform(move |()| value);
                            html! { <ConfigRadio key={id} name="write-hanzi-assistance" id={id} label={label} checked={props.options.assistance == value}
                                marker={RadioMarker::WritingAssistance} compact={true} {on_select} /> }
                        })}
                    </ConfigOptionGroup>
                </ConfigSection>
            </div>
            <div data-writing-prompt-settings="">
                <ConfigSection label="Word prompt" description="Choose which learning aids appear beneath the Hanzi title.">
                    <ConfigSwitch label="Show pinyin" description="Display the dictionary reading" checked={props.options.show_pinyin} marker={SwitchMarker::WritingPinyin} on_change={on_pinyin} />
                    <ConfigSwitch label="Show meaning" description="Display the dictionary definition" checked={props.options.show_meaning} marker={SwitchMarker::WritingMeaning} on_change={on_meaning} />
                    <ConfigSwitch label="Play pronunciation" description="Show a Mandarin Listen button" checked={props.options.playable_audio} marker={SwitchMarker::WritingAudio} on_change={on_audio} />
                </ConfigSection>
            </div>
        </ConfigPanel>
    }
}
