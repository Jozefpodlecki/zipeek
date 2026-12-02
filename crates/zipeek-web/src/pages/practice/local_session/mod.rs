mod ambient;
mod actions;
mod content;
mod layout;
mod exercise;
mod exercise_surface;
mod frame;
mod generation;
mod generation_error;
mod generation_hook;
mod history;
mod loading_character_hunt;
mod page;
mod persistence;
mod progress;
mod registry;
mod restore;
mod state;
mod summary;
#[cfg(debug_assertions)]
mod test_exercise;
#[cfg(test)]
mod tests;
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
