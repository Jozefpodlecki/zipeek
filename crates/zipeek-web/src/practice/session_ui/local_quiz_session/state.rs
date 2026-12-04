use std::{collections::BTreeSet, rc::Rc};
use yew::prelude::*;
use zipeek_core::practice::ExerciseVariant;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LocalQuizMode {
    Matching,
    MultipleChoice,
}

pub fn selected_quiz_format(token: &str, mode: LocalQuizMode) -> Result<ExerciseVariant, String> {
    let format =
        ExerciseVariant::from_seed_token(token).ok_or_else(|| "Unknown quiz format".to_owned())?;
    if format.is_mcq() != (mode == LocalQuizMode::MultipleChoice) {
        return Err("The saved format is incompatible with this quiz".to_owned());
    }
    Ok(format)
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct QuizInteractionState {
    pub(super) selected: Option<i32>,
    pub(super) selected_right: Option<i32>,
    pub(super) matched: BTreeSet<i32>,
    pub(super) wrong_attempts: u32,
    pub(super) item_mistakes: std::collections::BTreeMap<i32, u16>,
    pub(super) pairing_error: Option<String>,
    pub(super) last_incorrect: Option<(i32, i32)>,
}

pub enum QuizInteractionAction {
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
        Rc::new(next)
    }
}
