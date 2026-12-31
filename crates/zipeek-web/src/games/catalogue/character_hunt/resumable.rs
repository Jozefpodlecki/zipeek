use std::collections::HashMap;

use yew::prelude::*;
use zipeek_plugin_web::practice::instruction::InstructionIcon;
use zipeek_plugin_web::practice::surface::ExerciseSurface;

use super::{config::HuntConfig, session::HuntSession, vocabulary::*};

#[derive(Properties, PartialEq)]
pub struct ResumableCharacterHuntProps {
    pub vocabulary: HashMap<String, String>,
    pub seed: u64,
    pub on_completed: Callback<()>,
}

#[function_component(ResumableCharacterHunt)]
pub fn resumable_character_hunt(props: &ResumableCharacterHuntProps) -> Html {
    let configuration = HuntConfig::from_query(&props.vocabulary);
    let difficulty = configuration.difficulty;
    let current = use_hunt_vocabulary(configuration.vocabulary);
    let content = match &current {
        VocabularyLoadState::Loading => html! {
            <p role="status">{"Loading Character Hunt vocabulary…"}</p>
        },
        VocabularyLoadState::Failed(error) => html! {
            <p role="alert">{format!("Could not load Character Hunt vocabulary: {error}")}</p>
        },
        VocabularyLoadState::Empty => html! {
            <p role="alert">{"No eligible 2-3 character words were found. Skip this exercise or change the vocabulary source."}</p>
        },
        VocabularyLoadState::Ready(words) => html! {
            <HuntSession
                candidates={words.clone()}
                difficulty={difficulty}
                rounds={Some(1)}
                instance_seed={Some(props.seed)}
                on_completed={Some(props.on_completed.clone())}
            />
        },
    };

    html! {
        <div
            data-resumable-character-hunt=""
            class="w-full"
        >
            <ExerciseSurface
                icon={InstructionIcon::Exercise("character-hunt")}
                instruction="Use the meanings to find hidden words. Select characters in order."
            >
            {content}
            </ExerciseSurface>
        </div>
    }
}
