use zipeek_pedagogy::learning::LearningItem;
use zipeek_pedagogy::learning::assessment::{AssessmentEvidence, ExerciseVerdict};
use crate::vocabulary_round::VocabularyRoundResult;
use super::{TypedAnswerKind, capability};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnswerPhase {
    Editing,
    Reviewed { correct: bool },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AnswerState {
    pub phase: AnswerPhase,
    pub mistakes: u32,
    pub attempts: u32,
    pub retry_notice: bool,
}

impl Default for AnswerState {
    fn default() -> Self {
        Self {
            phase: AnswerPhase::Editing,
            mistakes: 0,
            attempts: 0,
            retry_notice: false,
        }
    }
}

pub enum AnswerAction {
    Reset,
    Submit { correct: bool, retry: bool },
    Edit,
}

impl AnswerState {
    pub fn transition(&self, action: AnswerAction) -> Option<Self> {
        match action {
            AnswerAction::Reset => Some(Self::default()),
            AnswerAction::Edit => Some(Self {
                retry_notice: false,
                ..self.clone()
            }),
            AnswerAction::Submit { correct, retry } => {
                if !matches!(self.phase, AnswerPhase::Editing) {
                    return None;
                }
                Some(Self {
                    phase: if !correct && retry {
                        AnswerPhase::Editing
                    } else {
                        AnswerPhase::Reviewed { correct }
                    },
                    mistakes: self.mistakes.saturating_add(u32::from(!correct)),
                    attempts: self.attempts.saturating_add(1),
                    retry_notice: !correct && retry,
                })
            }
        }
    }
}

impl AnswerState {
    pub fn round_result(
        &self,
        learning_item: LearningItem,
        target: String,
        kind: TypedAnswerKind,
        hint_visible: bool,
    ) -> Option<VocabularyRoundResult> {
        let AnswerPhase::Reviewed { correct } = self.phase else {
            return None;
        };
        let attempts = self.attempts.clamp(1, u16::MAX as u32) as u16;
        let mistakes = self.mistakes.min(u16::MAX as u32) as u16;
        let verdict = if !correct {
            ExerciseVerdict::Incorrect
        } else if mistakes > 0 || hint_visible {
            ExerciseVerdict::PartiallyCorrect
        } else {
            ExerciseVerdict::Correct
        };
        Some(VocabularyRoundResult {
            correct,
            attempts: self.attempts,
            mistakes: self.mistakes,
            item_evidence: vec![AssessmentEvidence {
                item: Some(learning_item),
                recognition_validated: false,
                capability: capability(kind),
                target,
                verdict,
                attempts,
                mistakes,
                hints: u16::from(hint_visible),
                assisted: hint_visible,
            }],
        })
    }
}
