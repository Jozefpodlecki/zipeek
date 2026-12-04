use std::{cell::RefCell, rc::Rc};

use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;

use crate::dictionary::BrowseController;

use super::model as word_sets;
use super::provider::WordSetsCommand;
use super::repository::WordSetRepository;
use super::state::{WordSetsAction, WordSetsFeedback, WordSetsState};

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
    operations: Rc<RefCell<OperationState>>,
    latest_browse: Rc<RefCell<Option<BrowseController>>>,
}

impl WordSetsController {
    fn execute(&self, browse: Option<BrowseController>) -> Callback<WordSetsCommand> {
        let state = self.state.clone();
        let storage = self.storage.clone();
        let operations = self.operations.clone();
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
            let course_source = match &command {
                WordSetsCommand::CreateFromCourse { source, .. } => Some(source.clone()),
                _ => None,
            };
            let mut next = existing.clone();
            let mutation = match command {
                WordSetsCommand::Create(name) => word_sets::create(&mut next, &name)
                    .map(|_| ("Word Set created".to_owned(), false, None)),
                WordSetsCommand::CreateFromCourse {
                    name,
                    word_ids,
                    source,
                } => word_sets::create_from_course(&mut next, &name, &word_ids, source)
                    .map(|_| ("Course Word Set created".to_owned(), false, None)),
                WordSetsCommand::Rename(name) => state
                    .target
                    .as_ref()
                    .ok_or_else(|| "Choose a personal Word Set".to_owned())
                    .and_then(|id| word_sets::rename(&mut next, id, &name))
                    .map(|_| ("Word Set renamed".to_owned(), false, None)),
                WordSetsCommand::Delete => state
                    .target
                    .as_ref()
                    .ok_or_else(|| "Choose a personal Word Set".to_owned())
                    .and_then(|id| word_sets::delete(&mut next, id))
                    .map(|_| ("Word Set deleted".to_owned(), true, None)),
                WordSetsCommand::Toggle(word_id) => state
                    .target
                    .as_ref()
                    .ok_or_else(|| "Choose a personal Word Set".to_owned())
                    .and_then(|set_id| {
                        word_sets::toggle_word(&mut next, set_id, word_id)?;
                        Ok(("Word Set updated".to_owned(), false, Some(set_id.clone())))
                    }),
                WordSetsCommand::Import(raw) => {
                    word_sets::merge_import(&mut next, &raw).map(|added| {
                        (
                            format!(
                                "Word Sets imported: {added} new set(s); matching names merged"
                            ),
                            false,
                            state.target.clone(),
                        )
                    })
                }
            };
            let expected = existing.clone();
            let (message, invalidate, changed_id) = match mutation {
                Ok(result) => result,
                Err(error) => {
                    if let Some(source) = course_source {
                        state.dispatch(WordSetsAction::CourseFeedback(
                            source,
                            WordSetsFeedback::Error(error),
                        ));
                    } else {
                        state.dispatch(WordSetsAction::Feedback(WordSetsFeedback::Error(error)));
                    }
                    return;
                }
            };
            operations.borrow_mut().begin_mutation();
            let state = state.clone();
            let storage = storage.clone();
            let browse = browse.clone();
            let operations = operations.clone();
            spawn_local(async move {
                let result = storage.write(expected, next.clone()).await;
                if !operations.borrow().mounted {
                    operations.borrow_mut().finish_mutation();
                    return;
                }
                match result.map(|()| (message, invalidate, changed_id)) {
                    Ok((message, invalidate, changed_id)) => {
                        if invalidate {
                            let _ = storage.set_active_dictionary_set(None);
                            if let Some(browse) = &browse {
                                browse.clear_word_set();
                            }
                            state.dispatch(WordSetsAction::Removed(next, message));
                        } else {
                            if let Some(id) = changed_id {
                                if let Some(browse) = &browse
                                    && let Some(set) = word_sets::find(&next, &id)
                                {
                                    browse.refresh_selected_word_set(
                                        id.as_str(),
                                        set.word_ids.clone(),
                                    );
                                }
                            }
                            state.dispatch(WordSetsAction::Committed(next, message.clone()));
                            if let Some(source) = course_source {
                                state.dispatch(WordSetsAction::CourseFeedback(
                                    source,
                                    WordSetsFeedback::Success(message),
                                ));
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
                        if let Some(source) = course_source {
                            state.dispatch(WordSetsAction::CourseFeedback(
                                source,
                                WordSetsFeedback::Error(error),
                            ));
                        } else {
                            state
                                .dispatch(WordSetsAction::Feedback(WordSetsFeedback::Error(error)));
                        }
                    }
                }
                operations.borrow_mut().finish_mutation();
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
                    .is_ok_and(|sets| word_sets::find(sets, selected).is_some())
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
                        match word_sets::find(sets, &id) {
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
    let controller = WordSetsController {
        state,
        storage,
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
