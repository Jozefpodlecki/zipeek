use std::rc::Rc;
use yew::prelude::*;

#[derive(Clone, Default, PartialEq, Eq)]
pub struct CatalogueState {
    pub query: String,
    pub page: usize,
    pub selected_only: bool,
}

pub enum CatalogueAction {
    Search(String),
    ToggleSelected,
    Page(usize),
}

impl Reducible for CatalogueState {
    type Action = CatalogueAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let mut next = (*self).clone();
        match action {
            CatalogueAction::Search(query) => {
                next.query = query;
                next.page = 0;
            }
            CatalogueAction::ToggleSelected => {
                next.selected_only = !next.selected_only;
                next.page = 0;
            }
            CatalogueAction::Page(page) => next.page = page,
        }
        Rc::new(next)
    }
}
