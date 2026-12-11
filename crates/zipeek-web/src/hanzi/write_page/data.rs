use std::{cell::Cell, rc::Rc};

use gloo::timers::callback::Timeout;
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_router::prelude::use_location;

use crate::dictionary::use_word_query_service;
use crate::word_sets::{UserWordSet, use_word_sets};

use super::{
    route_query, search,
    state::{self, WriteHanziAction, WriteHanziState},
};

#[hook]
pub fn use_write_hanzi_data() -> (UseReducerHandle<WriteHanziState>, Option<Vec<UserWordSet>>) {
    let location = use_location();
    let word_queries = use_word_query_service();
    let sets = use_word_sets();
    let available_sets = sets.available_sets().cloned();
    let has_sets = available_sets
        .as_ref()
        .is_some_and(|items| !items.is_empty());
    let initial_mode = if available_sets.as_ref().is_some_and(Vec::is_empty) {
        state::VocabularyMode::Search
    } else {
        state::VocabularyMode::Sets
    };
    let state = use_reducer(move || WriteHanziState {
        mode: initial_mode,
        ..WriteHanziState::default()
    });
    let direct_word_id = route_query::selected_word_id(location.as_ref());
    {
        let word_queries = word_queries.clone();
        let state = state.clone();
        use_effect_with(
            (word_queries.clone(), direct_word_id),
            move |(word_queries, requested)| {
                let word_queries = word_queries.clone();
                let active = Rc::new(Cell::new(true));
                if let Some(id) = *requested {
                    let pending = active.clone();
                    let word_queries = word_queries.clone();
                    let state = state.clone();
                    state.dispatch(WriteHanziAction::DirectLoading);
                    spawn_local(async move {
                        let response = async {
                            word_queries
                                .by_id(id)
                                .await
                                .map_err(|error| error.to_string())
                        }
                        .await;
                        if pending.get() {
                            state.dispatch(WriteHanziAction::DirectLoaded(response));
                        }
                    });
                }
                move || active.set(false)
            },
        );
    }

    {
        let state = state.clone();
        let current = state.query.clone();
        let mode = state.mode;
        use_effect_with((mode, current), move |(mode, query)| {
            let timeout = if *mode == state::VocabularyMode::Search {
                let query = query.trim().to_owned();
                Some(Timeout::new(300, move || {
                    state.dispatch(WriteHanziAction::SubmitSearch(query))
                }))
            } else {
                None
            };
            move || drop(timeout)
        });
    }

    let ids = if state.mode == state::VocabularyMode::Sets {
        sets.word_ids_for_id(state.selected_set.as_ref())
    } else {
        Vec::new()
    };
    let source_ready = state.mode == state::VocabularyMode::Search || has_sets;
    {
        let state = state.clone();
        let no_sets = available_sets.as_ref().is_some_and(Vec::is_empty);
        use_effect_with(no_sets, move |no_sets| {
            if *no_sets {
                state.dispatch(WriteHanziAction::WordSetsEmpty);
            }
        });
    }

    {
        let word_queries = word_queries.clone();
        let state = state.clone();
        use_effect_with(
            (
                word_queries.clone(),
                state.mode,
                state.selected_set.clone(),
                ids,
                state.submitted.clone(),
                source_ready,
                state.retry_generation,
            ),
            move |(word_queries, mode, selected_set, ids, submitted, source_ready, _)| {
                let word_queries = word_queries.clone();
                let alive = Rc::new(Cell::new(true));
                let pending = alive.clone();
                let source_mode = *mode;
                let selected_set = selected_set.clone();
                let ids = ids.clone();
                let submitted = submitted.clone();
                if *source_ready
                    && source_mode == state::VocabularyMode::Search
                    && submitted.is_empty()
                {
                    state.dispatch(WriteHanziAction::SearchLoaded {
                        mode: source_mode,
                        selected_set,
                        submitted,
                        result: Ok(Vec::new()),
                    });
                } else if *source_ready {
                    state.dispatch(WriteHanziAction::SearchLoading);
                    let state = state.clone();
                    spawn_local(async move {
                        let response = search::load(&word_queries, source_mode, &ids, &submitted)
                            .await
                            .map_err(|error| error.to_string());
                        if pending.get() {
                            state.dispatch(WriteHanziAction::SearchLoaded {
                                mode: source_mode,
                                selected_set,
                                submitted,
                                result: response,
                            });
                        }
                    });
                }
                move || alive.set(false)
            },
        );
    }

    (state, available_sets)
}
