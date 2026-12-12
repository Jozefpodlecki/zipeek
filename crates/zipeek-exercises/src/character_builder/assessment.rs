use zipeek_pedagogy::learning::LearningItem;
use zipeek_pedagogy::learning::assessment::{
    AssessmentCapability, AssessmentEvidence, ExerciseVerdict,
};

use super::state::{BuilderPhase, BuilderState};
use crate::vocabulary_round::VocabularyRoundResult;

impl BuilderState {
    pub fn round_result(
        &self,
        learning_item: LearningItem,
        target: String,
    ) -> Option<VocabularyRoundResult> {
        let BuilderPhase::Reviewed { correct } = self.phase else {
            return None;
        };
        Some(VocabularyRoundResult {
            correct,
            attempts: self.attempts,
            mistakes: self.mistakes,
            item_evidence: vec![AssessmentEvidence {
                item: Some(learning_item),
                recognition_validated: false,
                capability: AssessmentCapability::CharacterSequenceConstruction,
                target,
                verdict: if !correct {
                    ExerciseVerdict::Incorrect
                } else if self.mistakes == 0 {
                    ExerciseVerdict::Correct
                } else {
                    ExerciseVerdict::PartiallyCorrect
                },
                attempts: self.attempts.clamp(1, u16::MAX as u32) as u16,
                mistakes: self.mistakes.min(u16::MAX as u32) as u16,
                hints: 0,
                assisted: false,
            }],
        })
    }
}
