use yew::prelude::*;

use crate::dictionary::state::BrowseAction;
use crate::dictionary::state::BrowseInput;
use crate::dictionary::state::BrowseState;
use crate::dictionary::state::SearchMode;

#[derive(Clone, PartialEq)]
pub struct BrowseController(UseReducerHandle<BrowseState>);

impl BrowseController {
    pub(super) fn new(state: UseReducerHandle<BrowseState>) -> Self {
        Self(state)
    }

    pub(super) fn snapshot(&self) -> &BrowseState {
        &self.0
    }

    pub fn clear_word_set(&self) {
        self.0.dispatch(BrowseAction::Input(BrowseInput::WordSet(String::new())));
    }

    pub fn saved_word_set_reference(&self) -> Option<&str> {
        self.0.word_set.strip_prefix("saved:")
    }

    pub fn refresh_word_set(&self, word_ids: Vec<i32>) {
        self.0.dispatch(BrowseAction::SetChanged(word_ids));
    }

    pub fn refresh_selected_word_set(&self, reference: &str, word_ids: Vec<i32>) {
        if self.saved_word_set_reference() == Some(reference) && self.0.request.saved_word_ids.is_some() {
            self.refresh_word_set(word_ids);
        }
    }

    pub(super) fn submit_search(&self, mode: SearchMode) {
        self.0.dispatch(BrowseAction::SubmitSearch(mode));
    }

    pub(super) fn set_input(&self, input: BrowseInput) {
        self.0.dispatch(BrowseAction::Input(input));
    }

    pub(super) fn clear_filters(&self) {
        self.0.dispatch(BrowseAction::ClearFilters);
    }

    pub(super) fn set_scroll_top(&self, value: i32) {
        self.0.dispatch(BrowseAction::Scroll(value));
    }

    pub(super) fn first_page(&self) { self.0.dispatch(BrowseAction::First); }

    pub(super) fn last_page(&self) { self.0.dispatch(BrowseAction::Last); }

    pub(super) fn previous_page(&self) {
        self.0.dispatch(BrowseAction::Previous);
    }

    pub(super) fn next_page(&self) {
        self.0.dispatch(BrowseAction::Next);
    }

    pub(super) fn open_reference(&self, target: String) {
        self.0.dispatch(BrowseAction::OpenReference(target));
    }
}
