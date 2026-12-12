use crate::platform::browser::{use_browser_document, use_browser_navigator, use_browser_window};
use crate::platform::service_hooks::use_database_service;
use crate::platform::storage::use_local_storage;
use crate::settings::use_preferences_service;
use crate::shared::notifications::use_notification_bus;
use crate::word_sets::WordSetRepository;
use wasm_bindgen_futures::spawn_local;
use zipeek_browser::storage::{BrowserLockError, BrowserLockService, LockManager};

use crate::platform::database::context::DatabaseCommands;
use crate::platform::database::context::DatabaseStatus;
use crate::platform::database::context::Dictionary;
use crate::platform::database::state::DatabaseAction;
use crate::platform::database::state::DatabaseState;
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
use yew::prelude::*;
use zipeek_services::dictionary::Database;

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
                        dispatch.dispatch(DatabaseAction::Failed(request, error.into()));
                    }
                }
            });
            move || owner.borrow().cancel(request)
        });
    }
    let dictionary = Dictionary::new(owner.borrow().slot.clone());
    let storage = use_local_storage();
    let navigator = use_browser_navigator();
    let secure = use_browser_window().is_secure_context();
    let preferences = use_preferences_service();
    let notifications = use_notification_bus();
    let word_sets = use_memo(
        (
            storage,
            navigator,
            secure,
            cap_database_service,
            dictionary.clone(),
            preferences,
            notifications,
        ),
        |(storage, navigator, secure, service, dictionary, preferences, notifications)| {
            let locks = if *secure {
                LockManager::from_navigator(navigator).map(BrowserLockService::new)
            } else {
                Err(BrowserLockError::Unavailable)
            };
            WordSetRepository::new(
                storage.clone(),
                locks,
                service.clone(),
                dictionary.clone(),
                preferences.clone(),
                notifications.clone(),
            )
        },
    );
    html! {
        <ContextProvider<Dictionary> context={dictionary}>
            <ContextProvider<DatabaseCommands> context={DatabaseCommands::new(retry)}>
                <ContextProvider<DatabaseStatus> context={state.status.clone()}>
                    <ContextProvider<WordSetRepository> context={(*word_sets).clone()}>
                        {props.children.clone()}
                    </ContextProvider<WordSetRepository>>
                </ContextProvider<DatabaseStatus>>
            </ContextProvider<DatabaseCommands>>
        </ContextProvider<Dictionary>>
    }
}
