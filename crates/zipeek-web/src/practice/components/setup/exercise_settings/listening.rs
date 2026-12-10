use zipeek_ui::typography::Typography;
use super::widgets::{
    ConfigLayout, ConfigOptionGroup, ConfigPanel, ConfigRadio, ConfigSection, ConfigSwitch,
    PanelMarker, RadioMarker,
};
use zipeek_exercises::listening_choice::ListeningChoiceOptions;
use zipeek_exercises::listening_choice::ListeningHintVisibility;
use crate::practice::state::setup_flow::PracticeSetupAction;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct ListeningSettingsProps {
    pub options: ListeningChoiceOptions,
    pub on_action: Callback<PracticeSetupAction>,
}

#[function_component(ListeningSettings)]
pub fn listening_settings(props: &ListeningSettingsProps) -> Html {
    let on_pinyin = props
        .on_action
        .reform(PracticeSetupAction::SetListeningPinyin);
    let on_meaning = props
        .on_action
        .reform(PracticeSetupAction::SetListeningMeaning);
    let on_autoplay = props
        .on_action
        .reform(PracticeSetupAction::SetListeningAutoplay);
    html! {
        <ConfigPanel marker={PanelMarker::Listening}>
            <p class={Typography::BodyMuted.class()}>{"Choose when to reveal learning aids. Hints apply to every answer choice."}</p>
            {for [("pinyin", "Show pinyin", props.options.pinyin, on_pinyin), ("meaning", "Show meanings", props.options.meaning, on_meaning)].into_iter().map(|(id, title, selected, on_change)| html! {
                <ConfigSection key={id} label={title}>
                    <ConfigOptionGroup layout={ConfigLayout::Segments}>
                        {for [("never", ListeningHintVisibility::Never, "Never"), ("after", ListeningHintVisibility::AfterAnswer, "After answering"), ("always", ListeningHintVisibility::Always, "Always")].into_iter().map(|(key, value, label)| {
                            let on_select = on_change.reform(move |()| value);
                            html! { <ConfigRadio key={key} name={format!("listening-{id}")} id={format!("{id}-{key}")}
                                label={label} checked={selected == value} marker={RadioMarker::Listening} compact={true} {on_select} /> }
                        })}
                    </ConfigOptionGroup>
                </ConfigSection>
            })}
            <div data-listening-autoplay=""><ConfigSwitch label="Play audio automatically" description="Attempt playback when the question loads. The speaker remains available for replay." checked={props.options.autoplay} on_change={on_autoplay} /></div>
        </ConfigPanel>
    }
}
