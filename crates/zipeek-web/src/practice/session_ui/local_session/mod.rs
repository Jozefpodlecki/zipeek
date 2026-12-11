mod actions;
mod ambient;
mod content;
mod contextual_images;
mod controls;
mod exercise;
mod exercise_surface;
mod exit_dialog;
mod frame;
mod generation;
mod generation_error;
mod generation_hook;
mod history;
mod layout;
mod lifecycle;
mod loading_character_hunt;
mod page;
mod persistence;
mod progress;
mod registry;
mod replay;
mod state;
mod summary;
#[cfg(debug_assertions)]
mod test_exercise;
mod transition;

use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct LocalPracticeSessionProps {
    pub id: String,
}

#[function_component(LocalPracticeSession)]
pub fn local_practice_session(props: &LocalPracticeSessionProps) -> Html {
    html! { <page::LocalPracticeSessionPage key={props.id.clone()} id={props.id.clone()} /> }
}
