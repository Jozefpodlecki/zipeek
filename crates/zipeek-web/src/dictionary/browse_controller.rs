use std::ops::Deref;
use yew::prelude::*;

use crate::dictionary::state::BrowseAction;
use crate::dictionary::state::BrowseInput;
use crate::dictionary::state::BrowseState;
use crate::dictionary::state::SearchMode;

#[derive(Clone, PartialEq)]
pub(crate) struct BrowseController(pub(crate) UseReducerHandle<BrowseState>);

impl Deref for BrowseController {
    type Target = UseReducerHandle<BrowseState>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl BrowseController {
    pub(crate) fn submit_search(&self, mode: SearchMode) {
        self.0.dispatch(BrowseAction::SubmitSearch(mode));
    }

    pub(crate) fn set_input(&self, input: BrowseInput) {
        self.0.dispatch(BrowseAction::Input(input));
    }

    pub(crate) fn clear_filters(&self) {
        self.0.dispatch(BrowseAction::ClearFilters);
    }

    pub(crate) fn set_scroll_top(&self, value: i32) {
        self.0.dispatch(BrowseAction::Scroll(value));
    }

    pub(crate) fn first_page(&self) { self.0.dispatch(BrowseAction::First); }

    pub(crate) fn last_page(&self) { self.0.dispatch(BrowseAction::Last); }

    pub(crate) fn previous_page(&self) {
        self.0.dispatch(BrowseAction::Previous);
    }

    pub(crate) fn next_page(&self) {
        self.0.dispatch(BrowseAction::Next);
    }

    pub(crate) fn open_reference(&self, target: String) {
        self.0.dispatch(BrowseAction::OpenReference(target));
    }
}
