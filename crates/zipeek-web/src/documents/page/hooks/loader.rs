use std::cell::Cell;
use std::rc::Rc;

use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use zipeek_docs::{DocumentEntry, SearchIndex};

use crate::documents::hooks::use_document_service;
use crate::documents::service::DocumentError;

#[derive(Clone, PartialEq)]
pub enum LoadState<T> {
    Loading,
    Ready(T),
    Error(DocumentError),
}

#[hook]
pub fn use_index(request: u32) -> UseStateHandle<LoadState<Rc<Vec<DocumentEntry>>>> {
    let service = use_document_service();
    let state = use_state_eq(|| LoadState::Loading);
    {
        let state = state.clone();
        use_effect_with((request, service), move |(_, service)| {
            let service = service.clone();
            state.set(LoadState::Loading);
            let active = Rc::new(Cell::new(true));
            let task_active = active.clone();
            spawn_local(async move {
                let result = match service {
                    Ok(service) => service.load_index().await,
                    Err(error) => Err(error),
                };
                if task_active.get() {
                    state.set(match result {
                        Ok(items) => LoadState::Ready(Rc::new(items)),
                        Err(error) => {
                            log::warn!("Documentation catalogue: {error}");
                            LoadState::Error(error)
                        }
                    });
                }
            });
            move || active.set(false)
        });
    }
    state
}

#[hook]
pub fn use_document(
    path: String,
) -> UseStateHandle<LoadState<String>> {
    let service = use_document_service();
    let state = use_state_eq(|| LoadState::Loading);
    {
        let state = state.clone();
        use_effect_with((path, service), move |(path, service)| {
            let service = service.clone();
            state.set(LoadState::Loading);
            let active = Rc::new(Cell::new(true));
            let task_active = active.clone();
            let path = path.clone();
            spawn_local(async move {
                let result = match service {
                    Ok(service) => service.load_document(&path).await,
                    Err(error) => Err(error),
                };
                if task_active.get() {
                    state.set(match result {
                        Ok(text) => LoadState::Ready(text),
                        Err(error) => LoadState::Error(error),
                    });
                }
            });
            move || active.set(false)
        });
    }
    state
}

#[hook]
pub fn use_search_index(request: Option<u32>) -> UseStateHandle<LoadState<Rc<SearchIndex>>> {
    let service = use_document_service();
    let state = use_state_eq(|| LoadState::Loading);
    {
        let state = state.clone();
        use_effect_with((request, service), move |(request, service)| {
            let service = service.clone();
            let active = Rc::new(Cell::new(true));
            if request.is_some() {
                state.set(LoadState::Loading);
                let task_active = active.clone();
                spawn_local(async move {
                    let result = match service {
                        Ok(service) => service.load_search_index().await.map(Rc::new),
                        Err(error) => Err(error),
                    };
                    if task_active.get() {
                        state.set(match result {
                            Ok(index) => LoadState::Ready(index),
                            Err(error) => {
                                log::warn!("Documentation search: {error}");
                                LoadState::Error(error)
                            }
                        });
                    }
                });
            }
            move || active.set(false)
        });
    }
    state
}
