use std::collections::{BTreeMap, BTreeSet};

use super::{PairAttempt, QuizRound};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LocalQuizMode {
    Matching,
    MultipleChoice,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct QuizInteraction {
    pub(super) selected: Option<i32>,
    pending_choice: Option<i32>,
    pub(super) selected_right: Option<i32>,
    pub(super) matched: BTreeSet<i32>,
    pub(super) last_matched: Option<i32>,
    pub(super) wrong_attempts: u32,
    pub(super) item_mistakes: BTreeMap<i32, u16>,
    pub(super) pairing_error: Option<String>,
    pub(super) last_incorrect: Option<(i32, i32)>,
}

pub enum QuizInteractionAction {
    Reset,
    Select(i32),
    PreviewChoice(i32),
    ConfirmChoice,
    PickPrompt(i32),
    PickAnswer(i32),
    PairCorrect(i32),
    PairAlreadyMatched,
    PairIncorrect(i32, i32),
    PairError(String),
    ClearIncorrect,
}

impl QuizInteraction {
    pub fn selected(&self) -> Option<i32> {
        self.selected
    }

    pub fn pending_choice(&self) -> Option<i32> {
        self.pending_choice
    }

    pub fn selected_right(&self) -> Option<i32> {
        self.selected_right
    }

    pub fn matched(&self) -> &BTreeSet<i32> {
        &self.matched
    }

    pub fn wrong_attempts(&self) -> u32 {
        self.wrong_attempts
    }

    pub fn pairing_error(&self) -> Option<&str> {
        self.pairing_error.as_deref()
    }

    pub fn last_incorrect(&self) -> Option<(i32, i32)> {
        self.last_incorrect
    }

    pub fn ready(&self, round: &QuizRound, mode: LocalQuizMode) -> bool {
        match mode {
            LocalQuizMode::Matching => self.matched.len() == round.words.len(),
            LocalQuizMode::MultipleChoice => self.selected.is_some(),
        }
    }

    pub fn pick_prompt(&self, round: &QuizRound, left_id: i32) -> QuizInteractionAction {
        match self.selected_right {
            Some(right_id) => self.pair_action(round, left_id, right_id),
            None => QuizInteractionAction::PickPrompt(left_id),
        }
    }

    pub fn pick_answer(&self, round: &QuizRound, right_id: i32) -> QuizInteractionAction {
        match self.selected {
            Some(left_id) => self.pair_action(round, left_id, right_id),
            None => QuizInteractionAction::PickAnswer(right_id),
        }
    }

    fn pair_action(&self, round: &QuizRound, left_id: i32, right_id: i32) -> QuizInteractionAction {
        match round.evaluate_pair(&self.matched, left_id, right_id) {
            Ok(PairAttempt::Correct) => QuizInteractionAction::PairCorrect(right_id),
            Ok(PairAttempt::AlreadyMatched) => QuizInteractionAction::PairAlreadyMatched,
            Ok(PairAttempt::Incorrect) => QuizInteractionAction::PairIncorrect(left_id, right_id),
            Err(error) => {
                QuizInteractionAction::PairError(format!("Cannot validate this pair: {error:?}"))
            }
        }
    }

    pub fn transition(&self, action: QuizInteractionAction) -> Self {
        let mut next = self.clone();
        match action {
            QuizInteractionAction::Reset => next = Self::default(),
            QuizInteractionAction::Select(id) => {
                if next.selected.is_none() {
                    next.selected = Some(id);
                }
            }
            QuizInteractionAction::PreviewChoice(id) => {
                if next.selected.is_none() {
                    next.pending_choice = Some(id);
                }
            }
            QuizInteractionAction::ConfirmChoice => {
                if next.selected.is_none() {
                    next.selected = next.pending_choice.take();
                }
            }
            QuizInteractionAction::PickPrompt(id) => {
                if !next.matched.contains(&id) {
                    next.selected = Some(id);
                    next.selected_right = None;
                    next.pairing_error = None;
                    next.last_incorrect = None;
                }
            }
            QuizInteractionAction::PickAnswer(id) => {
                if !next.matched.contains(&id) {
                    next.selected_right = Some(id);
                    next.selected = None;
                    next.pairing_error = None;
                    next.last_incorrect = None;
                }
            }
            QuizInteractionAction::PairCorrect(id) => {
                next.matched.insert(id);
                next.last_matched = Some(id);
                next.selected = None;
                next.selected_right = None;
                next.pairing_error = None;
                next.last_incorrect = None;
            }
            QuizInteractionAction::PairAlreadyMatched => {
                next.selected = None;
                next.selected_right = None;
                next.pairing_error = Some("This pair has already been matched.".to_owned());
            }
            QuizInteractionAction::PairIncorrect(left, right) => {
                for id in [left, right] {
                    let count = next.item_mistakes.entry(id).or_default();
                    *count = count.saturating_add(1);
                }
                next.selected = None;
                next.selected_right = None;
                next.wrong_attempts = next.wrong_attempts.saturating_add(1);
                next.pairing_error = Some("Not a match. Try another pair.".to_owned());
                next.last_incorrect = Some((left, right));
            }
            QuizInteractionAction::PairError(error) => {
                next.selected = None;
                next.selected_right = None;
                next.pairing_error = Some(error);
            }
            QuizInteractionAction::ClearIncorrect => next.last_incorrect = None,
        }
        next
    }
}
