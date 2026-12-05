use std::rc::Rc;
use yew::Reducible;
use zipeek_core::WordId;

use crate::dictionary::{WordSpotlightData, WordSpotlightError, WordSpotlightSelection};

const HISTORY_LIMIT: usize = 32;

#[derive(Clone)]
pub enum SpotlightStatus {
    Loading,
    Ready,
    Failed(Rc<WordSpotlightError>),
}

#[derive(Clone)]
pub struct SpotlightState {
    pub selection: WordSpotlightSelection,
    pub revision: u64,
    pub status: SpotlightStatus,
    history: Vec<Rc<WordSpotlightData>>,
    position: usize,
    pub meaning_index: usize,
}

pub enum SpotlightAction {
    Configure(WordSpotlightSelection),
    Loaded(u64, Result<WordSpotlightData, WordSpotlightError>),
    Next,
    Previous,
    Retry,
    SelectMeaning(usize),
}

impl SpotlightState {
    pub fn new(selection: WordSpotlightSelection) -> Self {
        Self {
            selection,
            revision: 0,
            status: SpotlightStatus::Loading,
            history: Vec::new(),
            position: 0,
            meaning_index: 0,
        }
    }

    pub fn current(&self) -> Option<&WordSpotlightData> {
        self.history.get(self.position).map(Rc::as_ref)
    }

    pub fn previous_id(&self) -> Option<WordId> {
        self.current().map(|data| data.entry.word.id)
    }

    pub fn can_previous(&self) -> bool {
        !self.history.is_empty()
            && (self.position > 0 || matches!(self.status, SpotlightStatus::Failed(_)))
    }

    pub fn is_loading(&self) -> bool {
        matches!(self.status, SpotlightStatus::Loading)
    }

    fn start_loading(&mut self) {
        self.revision = self.revision.wrapping_add(1);
        self.status = SpotlightStatus::Loading;
        self.meaning_index = 0;
    }
}

impl Reducible for SpotlightState {
    type Action = SpotlightAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let mut next = (*self).clone();
        match action {
            SpotlightAction::Configure(selection) => {
                if selection == next.selection {
                    return self;
                }
                next.selection = selection;
                next.history.clear();
                next.position = 0;
                next.start_loading();
            }
            SpotlightAction::Loaded(revision, result) => {
                if revision != next.revision || !next.is_loading() {
                    return self;
                }
                match result {
                    Ok(data) => {
                        if next.previous_id() != Some(data.entry.word.id) || next.history.is_empty()
                        {
                            next.history.push(Rc::new(data));
                            if next.history.len() > HISTORY_LIMIT {
                                next.history.remove(0);
                            }
                        }
                        next.position = next.history.len() - 1;
                        next.status = SpotlightStatus::Ready;
                    }
                    Err(error) => next.status = SpotlightStatus::Failed(Rc::new(error)),
                }
            }
            SpotlightAction::Next if matches!(next.status, SpotlightStatus::Ready) => {
                next.meaning_index = 0;
                if next.position + 1 < next.history.len() {
                    next.position += 1;
                } else {
                    next.start_loading();
                }
            }
            SpotlightAction::Previous if next.can_previous() && !next.is_loading() => {
                if matches!(next.status, SpotlightStatus::Ready) {
                    next.position = next.position.saturating_sub(1);
                }
                next.status = SpotlightStatus::Ready;
                next.meaning_index = 0;
            }
            SpotlightAction::Retry if matches!(next.status, SpotlightStatus::Failed(_)) => {
                next.start_loading();
            }
            SpotlightAction::SelectMeaning(index)
                if matches!(next.status, SpotlightStatus::Ready) =>
            {
                if let Some(data) = next.current() {
                    next.meaning_index = index.min(data.meanings.len().saturating_sub(1));
                }
            }
            _ => return self,
        }
        Rc::new(next)
    }
}
