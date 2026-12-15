use std::{cell::RefCell, rc::Rc};

use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;

use crate::dictionary::BrowseController;
use zipeek_plugin_web::contexts::notifications::{NotificationService, use_notification_service};

use zipeek_db::word_sets;
use zipeek_application::personal_data::word_sets as mutations;
use zipeek_application::personal_data::{
    WordSetMutation, WordSetsAction, WordSetsCommand, WordSetsFeedback,
};
use zipeek_services::word_sets::WordSetRepository;
use zipeek_plugin_web::contexts::word_sets::WordSetsState;

struct OperationState {
    busy: bool,
    revision: u64,
    mounted: bool,
}

impl Default for OperationState {
    fn default() -> Self {
        Self {
            busy: false,
            revision: 0,
            mounted: true,
        }
    }
}

impl OperationState {
    fn can_start(&self) -> bool {
        self.mounted && !self.busy
    }

    fn begin_mutation(&mut self) {
        self.busy = true;
        self.revision = self.revision.wrapping_add(1);
    }

    fn begin_reload(&mut self) -> Option<u64> {
        if !self.can_start() {
            return None;
        }
        self.revision = self.revision.wrapping_add(1);
        Some(self.revision)
    }

    fn accepts(&self, revision: u64) -> bool {
        self.mounted && self.revision == revision
    }

    fn finish_mutation(&mut self) {
        self.busy = false;
    }
}

#[derive(Clone)]
struct WordSetsController {
    state: UseReducerHandle<WordSetsState>,
    storage: WordSetRepository,
    notifications: NotificationService,
    operations: Rc<RefCell<OperationState>>,
    latest_browse: Rc<RefCell<Option<BrowseController>>>,
}

impl WordSetsController {
    fn execute(&self, browse: Option<BrowseController>) -> Callback<WordSetsCommand> {
        let state = self.state.clone();
        let storage = self.storage.clone();
        let operations = self.operations.clone();
        let notifications = self.notifications.clone();
        Callback::from(move |command: WordSetsCommand| {
            if !operations.borrow().can_start() {
                return;
            }
            let Ok(existing) = &state.sets else {
                state.dispatch(WordSetsAction::Feedback(WordSetsFeedback::Error(
                    "Word Sets unavailable; retry loading".into(),
                )));
                return;
            };
            let mut next = existing.clone();
            let pending = match &command {
                WordSetsCommand::SetMembership { set, word, included } => WordSetMutation::Membership {
                    set: set.clone(), word: *word, included: *included,
                },
                _ => WordSetMutation::Other,
            };
            let membership = matches!(&pending, WordSetMutation::Membership { .. });
            let created = matches!(&command, WordSetsCommand::Create(_));
            let mutation = match command {
                WordSetsCommand::Create(name) => WordSetRepository::generate_id()
                    .and_then(|id| {
                        mutations::create(&mut next, id, &name).map_err(|error| error.to_string())
                    })
                    .map(|_| ("Word Set created".to_owned(), false, None)),
                WordSetsCommand::Rename { set, name } => mutations::rename(&mut next, &set, &name)
                    .map_err(|error| error.to_string())
                    .map(|_| ("Word Set renamed".to_owned(), false, None)),
                WordSetsCommand::Delete { set } => mutations::delete(&mut next, &set)
                    .map_err(|error| error.to_string())
                    .map(|_| {
                        (
                            "Word Set deleted".to_owned(),
                            state.target.as_ref() == Some(&set),
                            None,
                        )
                    }),
                WordSetsCommand::SetMembership { set, word, included } => {
                    mutations::set_membership(&mut next, &set, word, included)
                        .map_err(|error| error.to_string())
                        .map(|()| {
                            let message = if included {
                                "Word added to set"
                            } else {
                                "Word removed from set"
                            };
                            (message.to_owned(), false, Some(set))
                        })
                }
                WordSetsCommand::Import(raw) => mutations::merge_import(&mut next, &raw)
                    .map_err(|error| error.to_string())
                    .map(|added| {
                        (
                            format!("Word Sets imported: {added} new set(s); matching names merged"),
                            false,
                            state.target.clone(),
                        )
                    }),
            };
            let expected = existing.clone();
            let (message, invalidate, changed_id) = match mutation {
                Ok(result) => result,
                Err(error) => {
                    if membership {
                        notifications.error(error.clone());
                    }
                    state.dispatch(WordSetsAction::Feedback(WordSetsFeedback::Error(error)));
                    return;
                }
            };
            if membership && next == expected {
                return;
            }
            operations.borrow_mut().begin_mutation();
            state.dispatch(WordSetsAction::Mutation(Some(pending)));
            let state = state.clone();
            let storage = storage.clone();
            let browse = browse.clone();
            let operations = operations.clone();
            let notifications = notifications.clone();
            spawn_local(async move {
                let result = storage.write(expected, next.clone()).await;
                if !operations.borrow().mounted {
                    operations.borrow_mut().finish_mutation();
                    return;
                }
                match result.map(|()| (message, invalidate, changed_id)) {
                    Ok((message, invalidate, changed_id)) => {
                        if membership || created {
                            notifications.success(message.clone());
                        }
                        if invalidate {
                            let _ = storage.set_active_dictionary_set(None);
                            if let Some(browse) = &browse {
                                browse.clear_word_set();
                            }
                            state.dispatch(WordSetsAction::Removed(next, message));
                        } else {
                            if let Some(id) = changed_id {
                                if let Some(browse) = &browse
                                    && let Some(set) = mutations::find(&next, &id)
                                {
                                    browse.refresh_selected_word_set(
                                        id.as_str(),
                                        set.word_ids.clone(),
                                    );
                                }
                            }
                            let new_target = created
                                .then(|| next.last().map(|set| set.id.clone()))
                                .flatten();
                            state.dispatch(WordSetsAction::Committed(next, message.clone()));
                            if let Some(id) = new_target {
                                match storage.set_active_dictionary_set(Some(&id)) {
                                    Ok(()) => state.dispatch(WordSetsAction::Select(Some(id))),
                                    Err(error) => state.dispatch(WordSetsAction::Feedback(
                                        WordSetsFeedback::Error(error),
                                    )),
                                }
                            }
                        }
                    }
                    Err(error) => {
                        let refreshed = storage.read().await;
                        if !operations.borrow().mounted {
                            operations.borrow_mut().finish_mutation();
                            return;
                        }
                        state.dispatch(WordSetsAction::Loaded(refreshed));
                        if membership {
                            notifications.error(error.clone());
                        }
                        state.dispatch(WordSetsAction::Feedback(WordSetsFeedback::Error(error)));
                    }
                }
                operations.borrow_mut().finish_mutation();
                state.dispatch(WordSetsAction::Mutation(None));
            });
        })
    }

    fn select(&self) -> Callback<Option<word_sets::WordSetId>> {
        let state = self.state.clone();
        let storage = self.storage.clone();
        Callback::from(move |id: Option<word_sets::WordSetId>| {
            if let Some(selected) = id.as_ref() {
                if !state
                    .sets
                    .as_ref()
                    .is_ok_and(|sets| mutations::find(sets, selected).is_some())
                {
                    return;
                }
            }
            match storage.set_active_dictionary_set(id.as_ref()) {
                Ok(()) => state.dispatch(WordSetsAction::Select(id)),
                Err(error) => {
                    state.dispatch(WordSetsAction::Feedback(WordSetsFeedback::Error(error)))
                }
            }
        })
    }

    fn reload(&self) -> Callback<()> {
        let state = self.state.clone();
        let storage = self.storage.clone();
        let operations = self.operations.clone();
        let browse = self.latest_browse.clone();
        Callback::from(move |()| {
            let Some(request) = operations.borrow_mut().begin_reload() else {
                return;
            };
            let operations = operations.clone();
            let state = state.clone();
            let storage = storage.clone();
            let browse = browse.clone();
            spawn_local(async move {
                let result = storage.read().await;
                if !operations.borrow().accepts(request) {
                    return;
                }
                let current_browse = browse.borrow().clone();
                if let (Some(browse), Ok(sets)) = (&current_browse, &result) {
                    if let Some(id) = browse
                        .saved_word_set_reference()
                        .and_then(|value| value.parse::<word_sets::WordSetId>().ok())
                    {
                        match mutations::find(sets, &id) {
                            Some(set) => browse.refresh_word_set(set.word_ids.clone()),
                            None => browse.clear_word_set(),
                        }
                    }
                }
                state.dispatch(WordSetsAction::Loaded(result));
            });
        })
    }

    fn mount(&self) {
        self.operations.borrow_mut().mounted = true;
    }

    fn unmount(&self) {
        let mut operations = self.operations.borrow_mut();
        operations.mounted = false;
        operations.revision = operations.revision.wrapping_add(1);
    }
}

pub struct WordSetsBindings {
    pub execute: Callback<WordSetsCommand>,
    pub select: Callback<Option<word_sets::WordSetId>>,
    pub reload: Callback<()>,
    pub lifecycle: Callback<bool>,
}

#[hook]
pub fn use_word_sets_controller(
    state: UseReducerHandle<WordSetsState>,
    storage: WordSetRepository,
) -> WordSetsBindings {
    let operations = use_mut_ref(OperationState::default);
    let browse = use_context::<BrowseController>();
    let latest_browse = use_mut_ref(|| browse.clone());
    *latest_browse.borrow_mut() = browse.clone();
    let notifications = use_notification_service();
    let controller = WordSetsController {
        state,
        storage,
        notifications,
        operations,
        latest_browse,
    };
    let execute = controller.execute(browse);
    let select = controller.select();
    let reload = controller.reload();
    let lifecycle = Callback::from(move |mounted| {
        if mounted {
            controller.mount();
        } else {
            controller.unmount();
        }
    });
    WordSetsBindings {
        execute,
        select,
        reload,
        lifecycle,
    }
}
