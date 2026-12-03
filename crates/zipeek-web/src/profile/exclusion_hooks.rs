use wasm_bindgen_futures::spawn_local;

use crate::app::hooks::use_app_environment;
use crate::platform::database::hooks::use_word_query_service;
use crate::profile::exclusions;
use futures::future::{AbortHandle, Abortable};
use std::collections::BTreeSet;
use yew::prelude::*;
use zipeek_core::WordId;

#[derive(Clone, PartialEq)]
pub(crate) enum SavedExclusions {
    Loading,
    Ready(BTreeSet<WordId>),
    Failed,
}

pub(crate) struct ExclusionControls {
    pub status: SavedExclusions,
    pub retry: Callback<()>,
    pub reset: Callback<()>,
    pub reset_failed: bool,
}

#[hook]
pub(crate) fn use_saved_exclusions() -> ExclusionControls {
    let words = use_word_query_service();
    let environment = use_app_environment();
    let status = use_state_eq(|| SavedExclusions::Loading);
    let attempt = use_state(|| 0u64);
    let generation = use_mut_ref(|| 0u64);
    let reset_failed = use_state(|| false);
    let retry = {
        let generation = generation.clone();
        let status = status.clone();
        use_callback(attempt.clone(), move |(), attempt| {
            let next = generation.borrow().wrapping_add(1);
            *generation.borrow_mut() = next;
            status.set(SavedExclusions::Loading);
            attempt.set(next);
        })
    };
    let reset = {
        let generation = generation.clone();
        let status = status.clone();
        let reset_failed = reset_failed.clone();
        let storage = environment.local_storage.clone();
        use_callback((), move |(), _| match exclusions::reset_saved(&storage) {
            Ok(()) => {
                let next = generation.borrow().wrapping_add(1);
                *generation.borrow_mut() = next;
                reset_failed.set(false);
                status.set(SavedExclusions::Ready(BTreeSet::new()));
            }
            Err(error) => {
                log::warn!("{error}");
                reset_failed.set(true);
            }
        })
    };
    {
        let generation = generation.clone();
        let status = status.clone();
        let storage = environment.local_storage.clone();
        use_effect_with((words, *attempt), move |(words, request)| {
            let request = *request;
            let (abort, registration) = AbortHandle::new_pair();
            let ids = exclusions::read_saved(&storage);
            let words = words.clone();
            let load = async move {
                let result = words
                    .by_ids(&ids)
                    .await
                    .map(|words| words.into_iter().map(|word| word.id).collect())
                    .map_err(|error| error.to_string());
                if *generation.borrow() == request {
                    match result {
                        Ok(ids) => status.set(SavedExclusions::Ready(ids)),
                        Err(error) => {
                            log::error!("Excluded-word validation failed: {error}");
                            status.set(SavedExclusions::Failed);
                        }
                    }
                }
            };
            spawn_local(async move {
                let _ = Abortable::new(load, registration).await;
            });
            move || abort.abort()
        });
    }
    ExclusionControls {
        status: (*status).clone(),
        retry,
        reset,
        reset_failed: *reset_failed,
    }
}
