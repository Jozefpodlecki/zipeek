use std::rc::Rc;

use yew::Reducible;

use crate::services::{character_sets::CharacterStudySet, database::CharacterRegionPage};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct RequestKey {
    pub region: usize,
    pub page: usize,
}

#[derive(Clone, PartialEq, Eq)]
pub(super) enum RegionLoad {
    Loading,
    Failed { key: RequestKey, message: String },
    Ready { key: RequestKey, data: CharacterRegionPage },
}

#[derive(Clone, PartialEq)]
pub(super) struct CharactersState {
    pub region: usize,
    pub page: usize,
    pub load: RegionLoad,
    pub sets: Result<Vec<CharacterStudySet>, String>,
    pub feedback: Option<String>,
    pub reviewing: Option<String>,
}

pub(super) enum Action {
    SelectRegion(usize),
    SelectPage(usize),
    BeginLoad(RequestKey),
    LoadSucceeded { key: RequestKey, data: CharacterRegionPage },
    LoadFailed { key: RequestKey, message: String },
    Acquired(Vec<CharacterStudySet>),
    AcquisitionFailed(String),
    OpenReview(String),
    CloseReview,
}

impl CharactersState {
    pub fn new(sets: Result<Vec<CharacterStudySet>, String>) -> Self {
        Self {
            region: 0,
            page: 0,
            load: RegionLoad::Loading,
            sets,
            feedback: None,
            reviewing: None,
        }
    }

    pub fn key(&self) -> RequestKey {
        RequestKey { region: self.region, page: self.page }
    }

    pub fn current_page(&self) -> Option<&CharacterRegionPage> {
        match &self.load {
            RegionLoad::Ready { key, data } if *key == self.key() => Some(data),
            _ => None,
        }
    }

    pub fn error(&self) -> Option<&str> {
        match &self.load {
            RegionLoad::Failed { key, message } if *key == self.key() => Some(message),
            _ => None,
        }
    }
}

impl Reducible for CharactersState {
    type Action = Action;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let mut next = (*self).clone();
        match action {
            Action::SelectRegion(region) if region < 100 && region != next.region => {
                next.region = region;
                next.page = 0;
                next.load = RegionLoad::Loading;
                next.reviewing = None;
                next.feedback = None;
            }
            Action::SelectPage(page) if page != next.page => {
                next.page = page;
                next.load = RegionLoad::Loading;
            }
            Action::BeginLoad(key) if key == next.key() => {
                next.load = RegionLoad::Loading;
            }
            Action::LoadSucceeded { key, data } if key == next.key() => {
                next.load = RegionLoad::Ready { key, data };
            }
            Action::LoadFailed { key, message } if key == next.key() => {
                next.load = RegionLoad::Failed { key, message };
            }
            Action::Acquired(sets) => {
                next.sets = Ok(sets);
                next.feedback = Some("Study set acquired".to_owned());
            }
            Action::AcquisitionFailed(message) => {
                next.feedback = Some(message);
            }
            Action::OpenReview(id) => {
                next.reviewing = Some(id);
            }
            Action::CloseReview => {
                next.reviewing = None;
            }
            _ => return self,
        }
        Rc::new(next)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn region_navigation_resets_dependent_state() {
        let initial = Rc::new(CharactersState::new(Ok(Vec::new())));
        let current = initial.reduce(Action::OpenReview("radical-1".into()));
        let current = current.reduce(Action::SelectPage(3));
        let current = current.reduce(Action::SelectRegion(7));
        assert_eq!(current.key(), RequestKey { region: 7, page: 0 });
        assert!(current.reviewing.is_none());
        assert!(matches!(current.load, RegionLoad::Loading));
    }

    #[test]
    fn late_results_cannot_replace_current_selection() {
        let current = Rc::new(CharactersState::new(Ok(Vec::new())));
        let current = current.reduce(Action::SelectRegion(2));
        let stale = RequestKey { region: 0, page: 0 };
        let data = CharacterRegionPage { count: 0, characters: Vec::new(), radicals: Vec::new() };
        let current = current.reduce(Action::LoadSucceeded { key: stale, data });
        assert!(current.current_page().is_none());
        assert!(matches!(current.load, RegionLoad::Loading));
    }
}
