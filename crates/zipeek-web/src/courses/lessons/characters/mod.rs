use std::{cell::Cell, rc::Rc};

use crate::shared::notifications::use_notification_bus;
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;

use super::{
    track_navigation::{CourseTrack, CourseTrackNavigation},
    workspace::CourseWorkspace,
};
use crate::character_sets::{
    CharacterStudySet, use_character_set_repository, use_character_study_sets,
};
use crate::courses::use_course_repository;
use crate::platform::database::context::DatabaseStatus;
use crate::platform::database::hooks::use_database_status;

mod details;
mod explorer;
mod mosaic;
mod state;
mod study_sets;

use details::CharacterDetails;
use explorer::CharacterExplorer;
use mosaic::CharactersMosaic;
use state::{Action, CharactersState};

#[function_component(CharactersCoursePage)]
pub fn characters_course_page() -> Html {
    let state = use_reducer(|| CharactersState::new(Ok(Vec::new())));
    let repository = use_character_set_repository();
    let cap_notifications = use_notification_bus();
    let saved_sets = use_character_study_sets();
    {
        let state = state.clone();
        use_effect_with((*saved_sets).clone(), move |sets| {
            if let Some(result) = sets {
                match result {
                    Ok(sets) => state.dispatch(Action::Acquired(sets.clone())),
                    Err(error) => state.dispatch(Action::AcquisitionFailed(error.clone())),
                }
            }
        });
    }
    let queries = use_course_repository();
    let database_status = use_database_status();

    {
        let dispatch = state.dispatcher();
        let queries = queries.clone();
        use_effect_with(
            (state.region, state.page, database_status),
            move |(region, page, status)| {
                let alive = Rc::new(Cell::new(true));
                let key = state::RequestKey {
                    region: *region,
                    page: *page,
                };
                dispatch.dispatch(Action::BeginLoad(key));
                match status {
                    DatabaseStatus::Ready(_) => {
                        let alive_request = alive.clone();
                        let queries = queries.clone();
                        let dispatch = dispatch.clone();
                        spawn_local(async move {
                            let action =
                                match queries.character_region_page(key.region, key.page).await {
                                    Ok(data) => Action::LoadSucceeded { key, data },
                                    Err(error) => Action::LoadFailed {
                                        key,
                                        message: error.to_string(),
                                    },
                                };
                            if alive_request.get() {
                                dispatch.dispatch(action);
                            }
                        });
                    }
                    DatabaseStatus::Loading => {}
                    DatabaseStatus::Failed(message) => {
                        dispatch.dispatch(Action::LoadFailed {
                            key,
                            message: message.to_string(),
                        });
                    }
                }
                move || alive.set(false)
            },
        );
    }

    let on_select = {
        let state = state.clone();
        Callback::from(move |region: usize| state.dispatch(Action::SelectRegion(region)))
    };
    let on_page = {
        let state = state.clone();
        Callback::from(move |page: usize| state.dispatch(Action::SelectPage(page)))
    };
    let on_acquire = {
        let state = state.clone();
        let notifications = cap_notifications.learning.clone();
        Callback::from(move |set: CharacterStudySet| {
            let state = state.clone();
            let repository = repository.clone();
            let notifications = notifications.clone();
            spawn_local(async move {
                match repository.acquire(set).await {
                    Ok(sets) => {
                        notifications.publish();
                        state.dispatch(Action::Acquired(sets));
                    }
                    Err(error) => state.dispatch(Action::AcquisitionFailed(error.to_string())),
                }
            });
        })
    };
    html! {
        <section data-component="characters-course" class="mx-auto flex w-full max-w-[1500px] flex-col gap-3 py-1 lg:h-full lg:min-h-0 lg:overflow-hidden">
            <CourseTrackNavigation active={CourseTrack::Characters} />
            <CourseWorkspace
                mosaic={html! { <CharactersMosaic selected={state.region} on_select={on_select} /> }}
                explorer={html! { <CharacterExplorer state={(*state).clone()} on_page={on_page} /> }}
                details={html! { <CharacterDetails state={(*state).clone()} on_acquire={on_acquire} /> }}
            />
        </section>
    }
}
