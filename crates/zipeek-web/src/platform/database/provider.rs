use crate::platform::browser::use_browser_document;
use crate::platform::service_hooks::use_database_service;
use wasm_bindgen_futures::spawn_local;

use crate::platform::database::context::DatabaseCommands;
use crate::platform::database::context::DatabaseStatus;
use crate::platform::database::context::Dictionary;
use crate::platform::database::state::DatabaseAction;
use crate::platform::database::state::DatabaseState;
use crate::platform::database::queries::Database;
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
use yew::prelude::*;

#[derive(Default)]
struct RequestGate {
    generation: Cell<u64>,
    cancelled: Cell<bool>,
}

impl RequestGate {
    fn retry(&self) -> u64 {
        let generation = self.generation.get().wrapping_add(1);
        self.generation.set(generation);
        self.cancelled.set(false);
        generation
    }

    fn accepts(&self, generation: u64) -> bool {
        !self.cancelled.get() && self.generation.get() == generation
    }

    fn cancel(&self, generation: u64) -> bool {
        let current = self.accepts(generation);
        if current {
            self.cancelled.set(true);
        }
        current
    }
}

#[derive(Default)]
struct DatabaseOwner {
    gate: RequestGate,
    slot: Rc<RefCell<Option<Database>>>,
}

impl DatabaseOwner {
    fn retry(&self) -> u64 {
        let request = self.gate.retry();
        self.slot.borrow_mut().take();
        request
    }

    fn cancel(&self, request: u64) {
        if self.gate.cancel(request) {
            self.slot.borrow_mut().take();
        }
    }
}

#[derive(Properties, PartialEq)]
pub struct DatabaseProviderProps {
    pub children: Children,
}

#[function_component(DatabaseProvider)]
pub fn database_provider(props: &DatabaseProviderProps) -> Html {
    let cap_document = use_browser_document();
    let cap_database_service = use_database_service();
    let state = use_reducer_eq(DatabaseState::default);
    let owner = use_mut_ref(DatabaseOwner::default);
    let retry = {
        let owner = owner.clone();
        use_callback(state.dispatcher(), move |(), dispatch| {
            let request = owner.borrow().retry();
            dispatch.dispatch(DatabaseAction::Retry(request));
        })
    };
    {
        let owner = owner.clone();
        let dispatch = state.dispatcher();
        let document = cap_document.clone();
        let services = cap_database_service.clone();
        use_effect_with(state.request, move |request| {
            let request = *request;
            let pending = owner.clone();
            let document = document.clone();
            let services = services.clone();
            spawn_local(async move {
                let result = Database::open(&document, &services).await;
                if !pending.borrow().gate.accepts(request) {
                    return;
                }
                match result {
                    Ok(database) => {
                        let metadata = database.info.clone();
                        *pending.borrow().slot.borrow_mut() = Some(database);
                        dispatch.dispatch(DatabaseAction::Opened(request, metadata));
                    }
                    Err(error) => {
                        log::error!("{error}");
                        dispatch.dispatch(DatabaseAction::Failed(request, error.to_string()));
                    }
                }
            });
            move || owner.borrow().cancel(request)
        });
    }
    let dictionary = Dictionary::new(owner.borrow().slot.clone());
    html! {
        <ContextProvider<Dictionary> context={dictionary}>
            <ContextProvider<DatabaseCommands> context={DatabaseCommands::new(retry)}>
                <ContextProvider<DatabaseStatus> context={state.status.clone()}>
                    {props.children.clone()}
                </ContextProvider<DatabaseStatus>>
            </ContextProvider<DatabaseCommands>>
        </ContextProvider<Dictionary>>
    }
}

