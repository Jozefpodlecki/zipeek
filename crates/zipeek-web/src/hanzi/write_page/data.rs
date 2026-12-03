use std::{cell::Cell, rc::Rc};

use gloo::timers::callback::Timeout;
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_router::prelude::use_location;

use crate::platform::database::hooks::use_word_query_service;
use crate::word_sets::hooks::use_word_sets;
use crate::word_sets::model::find;
use crate::word_sets::model::UserWordSet;

use super::{
    route_query, search,
    state::{self, WriteHanziAction, WriteHanziState},
};

#[hook]
pub(super) fn use_write_hanzi_data() -> (
    UseReducerHandle<WriteHanziState>,
    Option<Vec<UserWordSet>>,
) {
    let location = use_location();
    let word_queries = use_word_query_service();
    let sets = use_word_sets();
    let state = use_reducer(WriteHanziState::default);
    let direct_word_id = route_query::selected_word_id(location.as_ref());
    {
        let word_queries = word_queries.clone();
        let state = state.clone();
        use_effect_with(direct_word_id, move |requested| {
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
        });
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

    let available_sets = sets.state.sets.as_ref().ok().cloned();
    let ids = available_sets
        .as_ref()
        .and_then(|items| {
            state
                .selected_set
                .as_ref()
                .and_then(|id| find(items, id))
                .or_else(|| {
                    if state.selected_set.is_none() {
                        items.first()
                    } else {
                        None
                    }
                })
        })
        .map(|set| set.word_ids.clone())
        .unwrap_or_default();

    {
        let word_queries = word_queries.clone();
        let state = state.clone();
        use_effect_with(
            (
                state.mode,
                state.selected_set.clone(),
                ids,
                state.submitted.clone(),
            ),
            move |(mode, selected_set, ids, submitted)| {
                let alive = Rc::new(Cell::new(true));
                let pending = alive.clone();
                let source_mode = *mode;
                let selected_set = selected_set.clone();
                let ids = ids.clone();
                let submitted = submitted.clone();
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
                move || alive.set(false)
            },
        );
    }

    (state, available_sets)
}
