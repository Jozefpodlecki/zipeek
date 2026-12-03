use crate::services::practice_session_store::{ExerciseOutcome, ExerciseVerdict};
use super::super::state::{LocalQuizMode, QuizInteractionAction, QuizInteractionState};
use std::rc::Rc;
use yew::Reducible;
use zipeek_core::practice::ExerciseVariant;
use zipeek_exercises::local_quiz::{QuizRound, QuizWord};

fn question() -> QuizRound {
    QuizRound {
        words: (1..=2)
            .map(|id| QuizWord {
                id,
                hanzi: format!("word{id}"),
                meaning: format!("meaning{id}"),
                pinyin: format!("pinyin{id}"),
            })
            .collect(),
        answer_id: 1,
        format: ExerciseVariant::MatchingHanziMeaning,
    }
}

#[test]
fn matching_preserves_retry_evidence_and_completion_gating() {
    let round = question();
    let mut state = Rc::new(QuizInteractionState::default());
    assert!(super::evaluate(&round, &state, LocalQuizMode::Matching, 1).is_none());
    state = state.reduce(QuizInteractionAction::PairIncorrect(1, 2));
    state = state.reduce(QuizInteractionAction::PairCorrect(1));
    assert!(super::evaluate(&round, &state, LocalQuizMode::Matching, 1).is_none());
    state = state.reduce(QuizInteractionAction::PairCorrect(2));
    let result = super::evaluate(&round, &state, LocalQuizMode::Matching, 1).unwrap();
    assert_eq!((result.attempts, result.mistakes), (3, 1));
    assert_eq!(result.verdict, ExerciseVerdict::Correct);
    assert!(result.valid());
    let encoded = serde_json::to_string(&ExerciseOutcome::Assessed(result)).unwrap();
    let restored: ExerciseOutcome = serde_json::from_str(&encoded).unwrap();
    assert!(restored.is_completed());
    assert_eq!(restored.verdict(), Some(ExerciseVerdict::Correct));
}

#[test]
fn multiple_choice_keeps_binary_results_and_rejects_missing_or_unknown_selections() {
    let round = question();
    let state = Rc::new(QuizInteractionState::default());
    assert!(super::evaluate(&round, &state, LocalQuizMode::MultipleChoice, 0).is_none());
    for (id, expected) in [
        (1, Some((ExerciseVerdict::Correct, 0))),
        (2, Some((ExerciseVerdict::Incorrect, 1))),
        (99, None),
    ] {
        let selected = state.clone().reduce(QuizInteractionAction::Select(id));
        let result = super::evaluate(&round, &selected, LocalQuizMode::MultipleChoice, 0);
        assert_eq!(
            result.map(|value| (value.verdict, value.mistakes)),
            expected
        );
    }
}

#[test]
fn matching_caps_counts_at_the_existing_assessment_boundary() {
    let round = question();
    let state = QuizInteractionState {
        matched: [1, 2].into_iter().collect(),
        wrong_attempts: u32::MAX,
        ..Default::default()
    };
    let result = super::evaluate(&round, &state, LocalQuizMode::Matching, 1).unwrap();
    assert_eq!((result.attempts, result.mistakes), (u16::MAX, u16::MAX));
}

#[test]
fn error_timeout_clears_only_the_visual_error() {
    let state = Rc::new(QuizInteractionState::default())
        .reduce(QuizInteractionAction::PairIncorrect(1, 2))
        .reduce(QuizInteractionAction::ClearIncorrect);
    assert_eq!(state.last_incorrect, None);
    assert_eq!(state.wrong_attempts, 1);
    assert!(state.pairing_error.is_some());
    let already = state.reduce(QuizInteractionAction::PairAlreadyMatched);
    assert_eq!(already.wrong_attempts, 1);
    let error = already.reduce(QuizInteractionAction::PairError("invalid pair".to_owned()));
    assert_eq!(error.wrong_attempts, 1);
}
