use std::{collections::BTreeSet, rc::Rc};
use yew::prelude::*;
use zipeek_core::practice::ExerciseVariant;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LocalQuizMode {
    Matching,
    MultipleChoice,
}

pub(super) fn selected_quiz_format(
    token: &str,
    mode: LocalQuizMode,
) -> Result<ExerciseVariant, String> {
    let format =
        ExerciseVariant::from_seed_token(token).ok_or_else(|| "Unknown quiz format".to_owned())?;
    if format.is_mcq() != (mode == LocalQuizMode::MultipleChoice) {
        return Err("The saved format is incompatible with this quiz".to_owned());
    }
    Ok(format)
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct QuizInteractionState {
    pub(super) selected: Option<i32>,
    pub(super) selected_right: Option<i32>,
    pub(super) matched: BTreeSet<i32>,
    pub(super) wrong_attempts: u32,
    pub(super) item_mistakes: std::collections::BTreeMap<i32,u16>,
    pub(super) pairing_error: Option<String>,
    pub(super) last_incorrect: Option<(i32, i32)>,
}

pub(super) enum QuizInteractionAction {
    Reset,
    Select(i32),
    PickPrompt(i32),
    PickAnswer(i32),
    PairCorrect(i32),
    PairAlreadyMatched,
    PairIncorrect(i32, i32),
    PairError(String),
    ClearIncorrect,
}

impl Reducible for QuizInteractionState {
    type Action = QuizInteractionAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let mut next = (*self).clone();
        match action {
            QuizInteractionAction::Reset => next = Self::default(),
            QuizInteractionAction::Select(id) => next.selected = Some(id),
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
                for id in [left,right] { let count = next.item_mistakes.entry(id).or_default(); *count = count.saturating_add(1); }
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
        Rc::new(next)
    }
}

#[cfg(test)]
mod format_tests {
    use super::*;

    #[test]
    fn matching_reducer_resets_selection_and_tracks_mistakes() {
        let state = Rc::new(QuizInteractionState::default())
            .reduce(QuizInteractionAction::PickPrompt(10))
            .reduce(QuizInteractionAction::PairIncorrect(10, 20));
        assert_eq!(state.selected, None);
        assert_eq!(state.wrong_attempts, 1);
        assert_eq!(state.last_incorrect, Some((10, 20)));
        let state = state
            .reduce(QuizInteractionAction::PickPrompt(10))
            .reduce(QuizInteractionAction::PairCorrect(20));
        assert!(state.matched.contains(&20));
        assert!(state.pairing_error.is_none());
        assert_eq!(state.wrong_attempts, 1);
        let state = state.reduce(QuizInteractionAction::Reset);
        assert_eq!(*state, QuizInteractionState::default());
    }

    #[test]
    fn repeated_wrong_pair_increments_attempt_generation() {
        let state = Rc::new(QuizInteractionState::default())
            .reduce(QuizInteractionAction::PairIncorrect(1, 2))
            .reduce(QuizInteractionAction::PairIncorrect(1, 2));
        assert_eq!(state.last_incorrect, Some((1, 2)));
        assert_eq!(state.wrong_attempts, 2);
    }

    #[test]
    fn matched_prompt_cannot_be_selected_again() {
        let state = Rc::new(QuizInteractionState::default())
            .reduce(QuizInteractionAction::PairCorrect(2))
            .reduce(QuizInteractionAction::PickPrompt(2));
        assert_eq!(state.selected, None);
        assert_eq!(state.matched.len(), 1);
    }

    #[test]
    fn selecting_answer_first_then_prompt_resets_both_sides_after_match() {
        let state = Rc::new(QuizInteractionState::default())
            .reduce(QuizInteractionAction::PickAnswer(20));
        assert_eq!(state.selected_right, Some(20));
        assert_eq!(state.selected, None);
        let state = state.reduce(QuizInteractionAction::PairCorrect(20));
        assert!(state.matched.contains(&20));
        assert_eq!(state.selected_right, None);
        assert_eq!(state.selected, None);
    }

    #[test]
    fn switching_columns_clears_previous_selection() {
        let state = Rc::new(QuizInteractionState::default())
            .reduce(QuizInteractionAction::PickAnswer(20))
            .reduce(QuizInteractionAction::PickPrompt(10));
        assert_eq!(state.selected, Some(10));
        assert_eq!(state.selected_right, None);
        let state = state.reduce(QuizInteractionAction::PickAnswer(20));
        assert_eq!(state.selected, None);
        assert_eq!(state.selected_right, Some(20));
    }

    #[test]
    fn saved_quiz_format_must_match_the_active_quiz_host() {
        assert!(selected_quiz_format("unknown-format", LocalQuizMode::Matching).is_err());
        for token in [
            "hanzi-eng",
            "eng-hanzi",
            "hanzi-to-meaning",
            "meaning-to-hanzi",
        ] {
            if let Some(variant) = ExerciseVariant::from_seed_token(token) {
                let correct_mode = if variant.is_mcq() {
                    LocalQuizMode::MultipleChoice
                } else {
                    LocalQuizMode::Matching
                };
                let wrong_mode = if variant.is_mcq() {
                    LocalQuizMode::Matching
                } else {
                    LocalQuizMode::MultipleChoice
                };
                assert_eq!(selected_quiz_format(token, correct_mode), Ok(variant));
                assert!(selected_quiz_format(token, wrong_mode).is_err());
            }
        }
    }
}

