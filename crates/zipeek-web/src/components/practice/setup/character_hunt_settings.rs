use super::exercise_settings::widgets::{ButtonMarker, ConfigButton, ConfigLayout, ConfigOptionGroup, ConfigPanel, ConfigSection, PanelMarker};
use yew::prelude::*;
use zipeek_exercises::character_hunt::Difficulty;

#[derive(Properties, PartialEq)]
pub struct CharacterHuntSettingsProps {
    pub selected: Difficulty,
    pub on_change: Callback<Difficulty>,
}

#[function_component(CharacterHuntSettings)]
pub fn character_hunt_settings(props: &CharacterHuntSettingsProps) -> Html {
    html! {
        <ConfigPanel marker={PanelMarker::Hunt}>
            <ConfigSection label="Difficulty" description="Grid size is fixed for each practice session. Larger boards have smaller Hanzi tiles.">
                <ConfigOptionGroup layout={ConfigLayout::Cards}>
                    {for Difficulty::ALL.into_iter().map(|difficulty| {
                        let on_select = props.on_change.reform(move |()| difficulty);
                        html! { <ConfigButton key={difficulty.key()} id={difficulty.key()} label={difficulty.label()}
                            description={format!("{} × {}", difficulty.size(), difficulty.size())} selected={props.selected == difficulty}
                            marker={ButtonMarker::HuntDifficulty} show_check={true} {on_select} /> }
                    })}
                </ConfigOptionGroup>
            </ConfigSection>
        </ConfigPanel>
    }
}
