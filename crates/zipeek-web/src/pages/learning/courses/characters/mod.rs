use std::{cell::Cell, rc::Rc};

use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;

use super::{track_navigation::{CourseTrack, CourseTrackNavigation}, workspace::CourseWorkspace};
use crate::{
    contexts::database::DatabaseStatus,
    hooks::{use_database_status, use_word_query_service},
    services::character_sets::{self, CharacterStudySet},
};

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
    let environment = crate::hooks::use_app_environment();
    let saved_sets = character_sets::use_character_study_sets();
    { let state=state.clone(); use_effect_with((*saved_sets).clone(),move |sets| {if let Some(result)=sets {match result {Ok(sets)=>state.dispatch(Action::Acquired(sets.clone())),Err(error)=>state.dispatch(Action::AcquisitionFailed(error.clone()))}} ||()}); }
    let queries = use_word_query_service();
    let database_status = use_database_status();

    {
        let dispatch = state.dispatcher();
        let queries = queries.clone();
        use_effect_with((state.region, state.page, database_status), move |(region, page, status)| {
            let alive = Rc::new(Cell::new(true));
            let key = state::RequestKey { region: *region, page: *page };
            dispatch.dispatch(Action::BeginLoad(key));
            match status {
                DatabaseStatus::Ready(_) => {
                    let alive_request = alive.clone();
                    let queries = queries.clone();
                    let dispatch = dispatch.clone();
                    spawn_local(async move {
                        let action = match queries.character_region_page(key.region, key.page).await {
                            Ok(data) => Action::LoadSucceeded { key, data },
                            Err(error) => Action::LoadFailed { key, message: error.to_string() },
                        };
                        if alive_request.get() {
                            dispatch.dispatch(action);
                        }
                    });
                }
                DatabaseStatus::Loading => {}
                DatabaseStatus::Failed(message) => {
                    dispatch.dispatch(Action::LoadFailed { key, message: message.clone() });
                }
            }
            move || alive.set(false)
        });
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
        let state=state.clone();let database=environment.services.database();let document=environment.document.clone();let notifications=environment.notifications.learning.clone();
        Callback::from(move |set:CharacterStudySet| {
            let state=state.clone();let database=database.clone();let document=document.clone();let notifications=notifications.clone();
            spawn_local(async move {match character_sets::acquire(&database,&document,set).await {
                Ok(sets)=>{notifications.publish();state.dispatch(Action::Acquired(sets));}
                Err(message)=>state.dispatch(Action::AcquisitionFailed(message)),
            }});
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::database::CharacterRegionPage;

    #[test]
    fn acquisition_preserves_character_and_radical_identity() {
        let page = CharacterRegionPage {
            count: 1,
            characters: vec![crate::services::database::CourseCharacter {
                character: "水".into(), unicode_scalar: 27700, radical_number: Some(85),
                stroke_count: Some(4), pinyin: Some("shui3".into()),
            }],
            radicals: vec![crate::services::database::CourseRadical { radical_number: 85, radical_glyph: "水".into() }],
        };
        let characters = study_sets::character_set(39, 0, &page).unwrap();
        let radicals = study_sets::radical_set(39, &page).unwrap();
        assert_eq!(characters.items[0].identity, "水");
        assert_eq!(radicals.items[0].identity, "85");
        assert_ne!(characters.id, radicals.id);
    }
}

