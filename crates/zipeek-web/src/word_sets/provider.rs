use crate::shared::notifications::use_notification_bus;
use crate::word_sets::use_word_set_repository;
use yew::prelude::*;
use zipeek_core::WordId;

use super::controller::{WordSetsBindings, use_word_sets_controller};
use crate::word_sets::model as word_sets;
use crate::word_sets::state::WordSetsAction;
use crate::word_sets::state::WordSetsFeedback;
use crate::word_sets::state::{WordSetMutation, WordSetsState};

#[derive(Clone)]
pub enum WordSetsCommand {
    Create(String),
    Rename {
        set: word_sets::WordSetId,
        name: String,
    },
    Delete {
        set: word_sets::WordSetId,
    },
    SetMembership {
        set: word_sets::WordSetId,
        word: WordId,
        included: bool,
    },
    Import(String),
}

#[derive(Clone, PartialEq)]
pub struct WordSetsContext {
    state: UseReducerHandle<WordSetsState>,
    execute: Callback<WordSetsCommand>,
    select: Callback<Option<word_sets::WordSetId>>,
    reload: Callback<()>,
}

impl WordSetsContext {
    pub fn snapshot(&self) -> &Result<Vec<word_sets::UserWordSet>, String> {
        &self.state.sets
    }

    pub fn target(&self) -> &Option<word_sets::WordSetId> {
        &self.state.target
    }

    pub fn feedback(&self) -> &Option<WordSetsFeedback> {
        &self.state.feedback
    }

    pub fn available_sets(&self) -> Option<&Vec<word_sets::UserWordSet>> {
        self.state.sets.as_ref().ok()
    }

    pub fn selected_set(&self) -> Option<&word_sets::UserWordSet> {
        word_sets::find(self.available_sets()?, self.state.target.as_ref()?)
    }

    pub fn word_ids_for_id(&self, id: Option<&word_sets::WordSetId>) -> Vec<i32> {
        let Some(items) = self.available_sets() else {
            return Vec::new();
        };
        let selected = match id {
            Some(id) => word_sets::find(items, id),
            None => items.first(),
        };
        selected.map(|set| set.word_ids.clone()).unwrap_or_default()
    }

    pub fn word_ids_for_selection(&self, reference: &str) -> Vec<i32> {
        if reference.is_empty() {
            return self.word_ids_for_id(None);
        }
        match reference.parse::<word_sets::WordSetId>() {
            Ok(id) => self.word_ids_for_id(Some(&id)),
            Err(_) => Vec::new(),
        }
    }

    pub fn report_feedback(&self, feedback: WordSetsFeedback) {
        self.state.dispatch(WordSetsAction::Feedback(feedback));
    }

    pub fn select(&self, id: Option<word_sets::WordSetId>) {
        self.select.emit(id);
    }

    pub fn reload(&self) {
        self.reload.emit(());
    }

    pub fn set_membership(&self, set: word_sets::WordSetId, word: WordId, included: bool) {
        self.emit(WordSetsCommand::SetMembership {
            set,
            word,
            included,
        });
    }

    pub fn busy(&self) -> bool {
        self.state.mutation.is_some()
    }

    pub fn pending_membership(&self, set: &word_sets::WordSetId) -> Option<(WordId, bool)> {
        match self.state.mutation.as_ref() {
            Some(WordSetMutation::Membership { set: pending, word, included }) if pending == set => {
                Some((*word, *included))
            }
            _ => None,
        }
    }

    pub fn emit(&self, command: WordSetsCommand) {
        self.execute.emit(command);
    }
}

#[derive(Properties, PartialEq)]
pub struct WordSetsProviderProps {
    pub children: Children,
}

#[function_component(WordSetsProvider)]
pub fn word_sets_provider(props: &WordSetsProviderProps) -> Html {
    let cap_notifications = use_notification_bus();
    let cap_word_sets = use_word_set_repository();
    let initial_storage = cap_word_sets.clone();
    let state =
        use_reducer_eq(move || WordSetsState::loading(initial_storage.active_dictionary_set()));
    let WordSetsBindings {
        execute,
        select,
        reload,
        lifecycle,
    } = use_word_sets_controller(state.clone(), cap_word_sets);
    {
        let reload = reload.clone();
        let notifications = cap_notifications.word_sets.clone();
        let lifecycle = lifecycle.clone();
        use_effect_with((), move |_| {
            lifecycle.emit(true);
            reload.emit(());
            let subscription = notifications.subscribe(move || reload.emit(()));
            move || {
                lifecycle.emit(false);
                drop(subscription);
            }
        });
    }

    let context = WordSetsContext {
        state,
        execute,
        select,
        reload,
    };
    html! {
        <ContextProvider<WordSetsContext> context={context}>
            {props.children.clone()}
        </ContextProvider<WordSetsContext>>
    }
}
