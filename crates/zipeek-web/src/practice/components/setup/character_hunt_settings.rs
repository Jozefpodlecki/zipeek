use super::exercise_settings::widgets::{
    ButtonMarker, ConfigButton, ConfigLayout, ConfigOptionGroup, ConfigPanel, ConfigSection,
    PanelMarker,
};
use yew::prelude::*;
use zipeek_exercises::character_hunt::Difficulty;
use zipeek_ui::typography::Typography;
use zipeek_plugin_web::contexts::dictionary::use_dictionary;

#[derive(Properties, PartialEq)]
pub struct CharacterHuntSettingsProps {
    pub selected: Difficulty,
    pub on_change: Callback<Difficulty>,
}

#[function_component(CharacterHuntSettings)]
pub fn character_hunt_settings(props: &CharacterHuntSettingsProps) -> Html {
    let database = use_dictionary().database().expect("Ready dictionary required");
    let Some(definition) = database.exercise_definition("character-hunt") else {
        return html! { <p role="alert">{"Exercise configuration is unavailable."}</p> };
    };
    html! {
        <ConfigPanel marker={PanelMarker::Hunt}>
            <p class={Typography::Caption.class()}>{"Practice-only; does not award mastery evidence."}</p>
            <ConfigSection label="Difficulty">
                <ConfigOptionGroup layout={ConfigLayout::Cards}>
                    {for definition.configuration.options_for("difficulty").into_iter().filter_map(|option| {
                        let difficulty = Difficulty::parse(option.text_value.as_deref()?)?;
                        let on_select = props.on_change.reform(move |()| difficulty);
                        Some(html! { <ConfigButton key={difficulty.key()} id={difficulty.key()} label={option.title.clone()}
                            description={format!("{} × {}", difficulty.size(), difficulty.size())} selected={props.selected == difficulty}
                            marker={ButtonMarker::HuntDifficulty} show_check={false} {on_select} /> })
                    })}
                </ConfigOptionGroup>
            </ConfigSection>
        </ConfigPanel>
    }
}
