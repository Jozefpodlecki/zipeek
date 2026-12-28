use crate::platform::storage::use_local_storage;
use wasm_bindgen_futures::spawn_local;
use zipeek_plugin_web::contexts::notifications::use_notification_bus;

use crate::dictionary::use_word_query_service;
use crate::profile::exclusions;
use futures::future::{AbortHandle, Abortable};
use std::collections::BTreeSet;
use yew::prelude::*;
use zipeek_core::WordId;

#[derive(Clone, PartialEq)]
pub enum SavedExclusions {
    Loading,
    Ready(BTreeSet<WordId>),
    Failed,
}

pub struct ExclusionControls {
    pub status: SavedExclusions,
}

#[hook]
pub fn use_saved_exclusions() -> ExclusionControls {
    let notifications = use_notification_bus().exclusions;
    let words = use_word_query_service();
    let cap_local_storage = use_local_storage();
    let status = use_state_eq(|| SavedExclusions::Loading);
    let attempt = use_state(|| 0u64);
    let generation = use_mut_ref(|| 0u64);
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
    {
        let retry = retry.clone();
        let notifications = notifications.clone();
        use_effect_with((), move |_| {
            let subscription = notifications.subscribe(move || retry.emit(()));
            move || drop(subscription)
        });
    }
    {
        let generation = generation.clone();
        let status = status.clone();
        let storage = cap_local_storage.clone();
        use_effect_with((words, *attempt), move |(words, request)| {
            let request = *request;
            let (abort, registration) = AbortHandle::new_pair();
            let ids = exclusions::read_saved(&storage);
            let words = words.clone();
            let load = async move {
                let result = words
                    .by_ids(ids.iter().copied())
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
    }
}
