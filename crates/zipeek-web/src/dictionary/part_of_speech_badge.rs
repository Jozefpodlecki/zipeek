use yew::prelude::*;
use zipeek_ui::display::{Badge, BadgeGroup};

#[derive(Properties, PartialEq)]
pub struct PartOfSpeechBadgesProps {
    pub codes: Vec<String>,
}

#[function_component(PartOfSpeechBadges)]
pub fn part_of_speech_badges(props: &PartOfSpeechBadgesProps) -> Html {
    if props.codes.is_empty() {
        return Html::default();
    }
    html! {
        <BadgeGroup label="Part of speech">
            {for props.codes.iter().map(|code| html! {
                <Badge class="capitalize"><>{code.replace('_', " ")}</></Badge>
            })}
        </BadgeGroup>
    }
}
