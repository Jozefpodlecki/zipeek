use std::ops::Deref;
use yew::prelude::*;

use crate::reducers::browse::{BrowseAction, BrowseInput, BrowseState, SearchMode};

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
