use zipeek_core::Word;
use zipeek_pedagogy::learning::LearningItem;
use zipeek_pedagogy::learning::assessment::{
    AssessmentCapability, AssessmentEvidence, ExerciseVerdict,
};

use super::state::MosaicState;
use crate::vocabulary_round::VocabularyRoundResult;

impl MosaicState {
    pub fn round_result(&self, words: &[Word]) -> Option<VocabularyRoundResult> {
        if self.matched.len() != words.len() || words.is_empty() {
            return None;
        }
        let item_evidence = words
            .iter()
            .enumerate()
            .map(|(pair, word)| {
                let mistakes = self
                    .pair_mistakes
                    .get(&pair)
                    .copied()
                    .unwrap_or_default()
                    .min(u16::MAX as u32) as u16;
                AssessmentEvidence {
                    item: Some(LearningItem::Vocabulary(word.id.as_i32())),
                    recognition_validated: false,
                    capability: AssessmentCapability::VocabularyMeaningMatching,
                    target: word.simplified.clone(),
                    verdict: if mistakes == 0 {
                        ExerciseVerdict::Correct
                    } else {
                        ExerciseVerdict::PartiallyCorrect
                    },
                    attempts: mistakes.saturating_add(1),
                    mistakes,
                    hints: 0,
                    assisted: false,
                }
            })
            .collect();
        Some(VocabularyRoundResult {
            correct: true,
            attempts: (self.matched.len() as u32).saturating_add(self.mistakes),
            mistakes: self.mistakes,
            item_evidence,
        })
    }
}
