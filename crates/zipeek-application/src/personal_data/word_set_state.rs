use super::word_sets::find;
use zipeek_core::WordId;
use zipeek_db::word_sets::{UserWordSet, WordSetId};

#[derive(Clone)]
pub enum WordSetsCommand {
    Create(String),
    Rename {
        set: WordSetId,
        name: String,
    },
    Delete {
        set: WordSetId,
    },
    SetMembership {
        set: WordSetId,
        word: WordId,
        included: bool,
    },
    Import(String),
}

#[derive(Clone, PartialEq)]
pub enum WordSetsFeedback {
    Success(String),
    Error(String),
}

#[derive(Clone, PartialEq)]
pub enum WordSetMutation {
    Membership { set: WordSetId, word: WordId, included: bool },
    Other,
}

#[derive(Clone, PartialEq)]
pub struct WordSetsState {
    pub sets: Result<Vec<UserWordSet>, String>,
    pub target: Option<WordSetId>,
    pub feedback: Option<WordSetsFeedback>,
    pub mutation: Option<WordSetMutation>,
}

pub enum WordSetsAction {
    Loaded(Result<Vec<UserWordSet>, String>),
    Select(Option<WordSetId>),
    Feedback(WordSetsFeedback),
    Mutation(Option<WordSetMutation>),
    Committed(Vec<UserWordSet>, String),
    Removed(Vec<UserWordSet>, String),
}

impl WordSetsState {
    pub fn loading(target: Option<WordSetId>) -> Self {
        Self {
            sets: Err("Loading Word Sets".into()),
            target,
            feedback: None,
            mutation: None,
        }
    }

    pub fn apply(&mut self, action: WordSetsAction) {
        match action {
            WordSetsAction::Loaded(sets) => {
                self.target = match &sets {
                    Ok(items)
                        if self
                            .target
                            .as_ref()
                            .is_some_and(|id| find(items, id).is_some()) =>
                    {
                        self.target.clone()
                    }
                    Ok(items) => items.first().map(|set| set.id.clone()),
                    Err(_) => None,
                };
                self.sets = sets;
                self.feedback = None;
            }
            WordSetsAction::Select(target) => {
                if target.as_ref().is_none_or(|id| {
                    self.sets
                        .as_ref()
                        .is_ok_and(|sets| find(sets, id).is_some())
                }) {
                    self.target = target;
                }
            }
            WordSetsAction::Mutation(mutation) => {
                self.mutation = mutation;
                if self.mutation.is_some() {
                    self.feedback = None;
                }
            }
            WordSetsAction::Feedback(feedback) => {
                self.feedback = Some(feedback);
            }
            WordSetsAction::Committed(sets, message) => {
                if self
                    .target
                    .as_ref()
                    .is_none_or(|id| find(&sets, id).is_none())
                {
                    self.target = sets.last().map(|set| set.id.clone());
                }
                self.sets = Ok(sets);
                self.feedback = Some(WordSetsFeedback::Success(message));
            }
            WordSetsAction::Removed(sets, message) => {
                self.target = sets.first().map(|set| set.id.clone());
                self.sets = Ok(sets);
                self.feedback = Some(WordSetsFeedback::Success(message));
            }
        }
    }

    pub fn available_sets(&self) -> Option<&Vec<UserWordSet>> {
        self.sets.as_ref().ok()
    }

    pub fn selected_set(&self) -> Option<&UserWordSet> {
        find(self.available_sets()?, self.target.as_ref()?)
    }

    pub fn word_ids_for_id(&self, id: Option<&WordSetId>) -> Vec<i32> {
        let Some(items) = self.available_sets() else {
            return Vec::new();
        };
        let selected = match id {
            Some(id) => find(items, id),
            None => items.first(),
        };
        selected.map(|set| set.word_ids.clone()).unwrap_or_default()
    }

    pub fn word_ids_for_selection(&self, reference: &str) -> Vec<i32> {
        if reference.is_empty() {
            return self.word_ids_for_id(None);
        }
        match reference.parse::<WordSetId>() {
            Ok(id) => self.word_ids_for_id(Some(&id)),
            Err(_) => Vec::new(),
        }
    }

    pub fn busy(&self) -> bool {
        self.mutation.is_some()
    }

    pub fn pending_membership(&self, set: &WordSetId) -> Option<(WordId, bool)> {
        match self.mutation.as_ref() {
            Some(WordSetMutation::Membership { set: pending, word, included }) if pending == set => {
                Some((*word, *included))
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(value: u8) -> UserWordSet {
        UserWordSet {
            id: format!("{value:032x}").parse().unwrap(),
            name: value.to_string(),
            word_ids: vec![i32::from(value)],
        }
    }

    #[test]
    fn selection_survives_reload_and_falls_back_after_removal() {
        let first = set(1);
        let second = set(2);
        let mut state = WordSetsState::loading(Some(second.id.clone()));
        state.apply(WordSetsAction::Loaded(Ok(vec![first.clone(), second.clone()])));
        assert_eq!(state.selected_set(), Some(&second));
        assert_eq!(state.word_ids_for_selection(""), vec![1]);
        assert_eq!(state.word_ids_for_selection(second.id.as_str()), vec![2]);
        assert!(state.word_ids_for_selection("invalid").is_empty());
        state.apply(WordSetsAction::Select(Some(set(3).id)));
        assert_eq!(state.selected_set(), Some(&second));
        state.apply(WordSetsAction::Removed(vec![first.clone()], "Removed".into()));
        assert_eq!(state.selected_set(), Some(&first));
        state.apply(WordSetsAction::Loaded(Err("Unavailable".into())));
        assert!(state.selected_set().is_none());
    }

    #[test]
    fn pending_membership_is_scoped_to_the_selected_mutation() {
        let first = set(1);
        let second = set(2);
        let word = WordId::try_from(1_i64).unwrap();
        let mut state = WordSetsState::loading(None);
        state.apply(WordSetsAction::Feedback(WordSetsFeedback::Error("Prior error".into())));
        state.apply(WordSetsAction::Mutation(Some(WordSetMutation::Membership {
            set: first.id.clone(), word, included: true,
        })));
        assert!(state.busy());
        assert!(state.feedback.is_none());
        assert_eq!(state.pending_membership(&first.id), Some((word, true)));
        assert_eq!(state.pending_membership(&second.id), None);
        state.apply(WordSetsAction::Mutation(None));
        assert!(!state.busy());
    }
}
