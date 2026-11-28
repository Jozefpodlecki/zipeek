use super::state::{LocalQuizMode, QuizInteractionState};
use crate::services::practice_session_store::{ExerciseAssessment, ExerciseVerdict};
use zipeek_exercises::local_quiz::QuizRound;

pub(super) fn evaluate(
    question: &QuizRound,
    interaction: &QuizInteractionState,
    mode: LocalQuizMode,
) -> Option<ExerciseAssessment> {
    Some(match mode {
        LocalQuizMode::MultipleChoice => {
            let Some(selected) = interaction.selected else {
                return None;
            };
            let Ok(correct) = question.grade(selected) else {
                return None;
            };
            ExerciseAssessment {
                verdict: if correct {
                    ExerciseVerdict::Correct
                } else {
                    ExerciseVerdict::Incorrect
                },
                attempts: 1,
                mistakes: u16::from(!correct),
                hints: 0,
                assisted: false,
                item_evidence: Vec::new(),
            }
        }
        LocalQuizMode::Matching => {
            if interaction.matched.len() != question.words.len() {
                return None;
            }
            let mistakes = interaction.wrong_attempts.min(u16::MAX as u32) as u16;
            ExerciseAssessment {
                verdict: ExerciseVerdict::Correct,
                attempts: (question.words.len() as u32)
                    .saturating_add(interaction.wrong_attempts)
                    .clamp(1, u16::MAX as u32) as u16,
                mistakes,
                hints: 0,
                assisted: false,
                item_evidence: Vec::new(),
            }
        }
    })
}
