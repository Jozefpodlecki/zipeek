use wasm_bindgen_futures::spawn_local;

use super::track_navigation::{CourseTrack, CourseTrackNavigation};
use crate::word_sets::WordSetsCommand;
use crate::platform::database::context::DatabaseStatus;
use crate::platform::database::hooks::use_database_commands;
use crate::platform::database::hooks::use_database_status;
use crate::platform::database::hooks::use_word_query_service;
use crate::word_sets::{COURSE_WORD_SET_SIZE, CourseWordSetSource, use_word_sets};
use std::{
    cell::{Cell, RefCell},
    collections::VecDeque,
    rc::Rc,
};
use yew::prelude::*;
use zipeek_core::Word;
use zipeek_pedagogy::curriculum::VOCABULARY_REGIONS as COURSES;

mod data;
mod loading;
mod mosaic;
mod region_details;
mod state;
mod vocabulary_geometry;
mod word_explorer;

use super::workspace::CourseWorkspace;
use mosaic::VocabularyMosaic;
use region_details::RegionDetails;
use state::{RegionLoad, VocabularyAction, VocabularyState};
use word_explorer::WordExplorer;

const WORD_SET_SIZE: usize = COURSE_WORD_SET_SIZE;
const CACHE_LIMIT: usize = 4;
type WordCache = VecDeque<(usize, Rc<Vec<Word>>)>;

fn word_set_name(title: &str, index: usize) -> String {
    format!("{title} - {}", index + 1)
}

fn cache_insert(cache: &mut WordCache, index: usize, words: Rc<Vec<Word>>) {
    cache.retain(|(key, _)| *key != index);
    cache.push_back((index, words));
    while cache.len() > CACHE_LIMIT {
        cache.pop_front();
    }
}

#[function_component(VocabularyCoursePage)]
pub fn vocabulary_course_page() -> Html {
    let state = use_reducer_eq(VocabularyState::default);
    let word_queries = use_word_query_service();
    let database_status = use_database_status();
    let database_commands = use_database_commands();
    let sets = use_word_sets();
    let cache = use_mut_ref(WordCache::new);

    {
        let word_queries = word_queries.clone();
        let state = state.clone();
        let cache = cache.clone();
        let database_status = database_status.clone();
        use_effect_with(
            (state.selected, state.request, database_status),
            move |(selected, request, status)| {
                let active = Rc::new(Cell::new(true));
                let pending = active.clone();
                let index = *selected;
                let request_id = *request;
                match status {
                    DatabaseStatus::Loading => {
                        cache.borrow_mut().clear();
                        state.dispatch(VocabularyAction::DictionaryWaiting {
                            selected: index,
                            request: request_id,
                        });
                    }
                    DatabaseStatus::Failed(message) => {
                        cache.borrow_mut().clear();
                        state.dispatch(VocabularyAction::DictionaryFailed {
                            selected: index,
                            request: request_id,
                            message: message.clone(),
                        });
                    }
                    DatabaseStatus::Ready(_) => {
                        let cached = cache
                            .borrow()
                            .iter()
                            .find(|(key, _)| *key == index)
                            .map(|(_, words)| words.clone());
                        if let Some(words) = cached {
                            state.dispatch(VocabularyAction::Loaded {
                                selected: index,
                                request: request_id,
                                result: Ok(words),
                            });
                        } else {
                            let word_queries = word_queries.clone();
                            let cache = cache.clone();
                            let state = state.clone();
                            spawn_local(async move {
                                let result = async {
                                    let course = COURSES.get(index).ok_or_else(|| {
                                        "Vocabulary collection unavailable".to_owned()
                                    })?;
                                    let matches = word_queries
                                        .by_simplified(course.hanzi)
                                        .await
                                        .map_err(|error| error.to_string())?;
                                    data::resolve_course_words(course, matches).map(Rc::new)
                                }
                                .await;
                                if pending.get() {
                                    if let Ok(words) = &result {
                                        cache_insert(&mut cache.borrow_mut(), index, words.clone());
                                    }
                                    state.dispatch(VocabularyAction::Loaded {
                                        selected: index,
                                        request: request_id,
                                        result,
                                    });
                                }
                            });
                        }
                    }
                }
                move || active.set(false)
            },
        );
    }

    let on_retry = {
        let state = state.clone();
        let database_commands = database_commands.clone();
        let database_status = database_status.clone();
        Callback::from(move |_: MouseEvent| {
            if matches!(database_status, DatabaseStatus::Failed(_)) {
                database_commands.retry();
            } else {
                state.dispatch(VocabularyAction::Retry);
            }
        })
    };
    let on_select = {
        let state = state.clone();
        Callback::from(move |index: usize| state.dispatch(VocabularyAction::Select(index)))
    };
    let on_previous = {
        let state = state.clone();
        Callback::from(move |_: MouseEvent| state.dispatch(VocabularyAction::PreviousPage))
    };
    let on_next = {
        let state = state.clone();
        Callback::from(move |_: MouseEvent| state.dispatch(VocabularyAction::NextPage))
    };
    let on_acquire = {
        let sets = sets.clone();
        let state = state.clone();
        Callback::from(move |index: usize| {
            if let (Some(course), RegionLoad::Ready(words)) =
                (COURSES.get(state.selected), &state.load)
            {
                if let Some(chunk) = words.chunks(WORD_SET_SIZE).nth(index) {
                    sets.emit(WordSetsCommand::CreateFromCourse {
                        name: word_set_name(course.title, index),
                        word_ids: chunk.iter().map(|word| word.id.as_i32()).collect(),
                        source: CourseWordSetSource {
                            region_id: course.id,
                            set_index: (index + 1) as u16,
                        },
                    });
                }
            }
        })
    };
    html! {
        <section
            data-component="vocabulary-courses"
            class="mx-auto flex w-full max-w-[1500px] flex-col gap-3 py-1 lg:h-full lg:min-h-0 lg:overflow-hidden"
        >
            <CourseTrackNavigation active={CourseTrack::Vocabulary} />
            <CourseWorkspace
                mosaic={html! {
                    <VocabularyMosaic
                        selected={state.selected}
                        on_select={on_select}
                    />
                }}
                explorer={html! {
                    <WordExplorer
                        load={state.load.clone()}
                        page={state.page}
                        on_previous={on_previous}
                        on_next={on_next}
                    />
                }}
                details={html! {
                    <RegionDetails
                        selected={state.selected}
                        load={state.load.clone()}
                        on_retry={on_retry}
                        on_acquire={on_acquire}
                    />
                }}
            />
        </section>
    }
}

