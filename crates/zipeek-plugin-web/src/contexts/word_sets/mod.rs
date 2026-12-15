mod state;

pub use state::WordSetsState;
use yew::prelude::*;
use zipeek_application::personal_data::{WordSetsAction, WordSetsCommand, WordSetsFeedback};
use zipeek_core::WordId;
use zipeek_db::word_sets;
use zipeek_services::word_sets::WordSetRepository;

#[derive(Clone, PartialEq)]
pub struct WordSetsContext {
    state: UseReducerHandle<WordSetsState>,
    execute: Callback<WordSetsCommand>,
    select: Callback<Option<word_sets::WordSetId>>,
    reload: Callback<()>,
}

impl WordSetsContext {
    pub fn new(
        state: UseReducerHandle<WordSetsState>,
        execute: Callback<WordSetsCommand>,
        select: Callback<Option<word_sets::WordSetId>>,
        reload: Callback<()>,
    ) -> Self {
        Self {
            state,
            execute,
            select,
            reload,
        }
    }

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
        self.state.available_sets()
    }

    pub fn selected_set(&self) -> Option<&word_sets::UserWordSet> {
        self.state.selected_set()
    }

    pub fn word_ids_for_id(&self, id: Option<&word_sets::WordSetId>) -> Vec<i32> {
        self.state.word_ids_for_id(id)
    }

    pub fn word_ids_for_selection(&self, reference: &str) -> Vec<i32> {
        self.state.word_ids_for_selection(reference)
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
        self.state.busy()
    }

    pub fn pending_membership(&self, set: &word_sets::WordSetId) -> Option<(WordId, bool)> {
        self.state.pending_membership(set)
    }

    pub fn emit(&self, command: WordSetsCommand) {
        self.execute.emit(command);
    }
}

#[hook]
pub fn use_word_sets() -> WordSetsContext {
    use_context::<WordSetsContext>().expect("WordSetsProvider must wrap Word Set consumers")
}

#[hook]
pub fn use_word_set_repository() -> WordSetRepository {
    use_context::<WordSetRepository>().expect("Application word sets provider is required")
}
