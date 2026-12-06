//! Handwriting observations are not recognition or whole-character mastery credit.
use crate::learning::{
    LearningItem,
    assessment::{AssessmentCapability, AssessmentEvidence, ExerciseAssessment, ExerciseVerdict},
};

/// Cumulative learner activity, plus the immutable challenge prefix. All counts are
/// provided by the completed handwriting session, never by animation callbacks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WritingObservation {
    pub prefilled: usize,
    pub independently_drawn: usize,
    pub accepted_attempts: usize,
    pub rejected_attempts: usize,
    pub automatic_assistance: usize,
    pub demonstrations: usize,
    pub full_outline: bool,
}

impl WritingObservation {
    pub fn evidence(self, character: char) -> AssessmentEvidence {
        let mistakes = bounded(self.rejected_attempts);
        let attempts = bounded(
            self.accepted_attempts
                .saturating_add(self.rejected_attempts),
        )
        .max(1);
        let hints = bounded(
            self.automatic_assistance
                .saturating_add(self.demonstrations)
                .saturating_add(self.full_outline as usize),
        );
        let assisted = self.prefilled > 0 || hints > 0;
        let verdict = if self.independently_drawn == 0 {
            ExerciseVerdict::Incorrect
        } else if mistakes == 0 && !assisted {
            ExerciseVerdict::Correct
        } else {
            ExerciseVerdict::PartiallyCorrect
        };
        let item = LearningItem::Hanzi(character);
        AssessmentEvidence {
            capability: AssessmentCapability::HandwritingStrokeCompletion,
            target: character.to_string(),
            item: item.valid().then_some(item),
            recognition_validated: false,
            verdict,
            attempts,
            mistakes,
            hints,
            assisted,
        }
    }
}

fn bounded(count: usize) -> u16 {
    count.min(u16::MAX as usize) as u16
}

/// Aggregate a completed ordered word exercise. The host remains responsible
/// for accepting each character result at most once and advancing the session.
pub fn summarize(evidence: &[AssessmentEvidence]) -> Option<ExerciseAssessment> {
    if evidence.is_empty()
        || evidence.len() > 160
        || evidence.iter().any(|item| {
            item.capability != AssessmentCapability::HandwritingStrokeCompletion || !item.valid()
        })
    {
        return None;
    }
    let count = |field: fn(&AssessmentEvidence) -> u16| {
        evidence
            .iter()
            .fold(0u16, |total, item| total.saturating_add(field(item)))
    };
    let verdict = if evidence
        .iter()
        .all(|item| item.verdict == ExerciseVerdict::Correct)
    {
        ExerciseVerdict::Correct
    } else if evidence
        .iter()
        .all(|item| item.verdict == ExerciseVerdict::Incorrect)
    {
        ExerciseVerdict::Incorrect
    } else {
        ExerciseVerdict::PartiallyCorrect
    };
    Some(ExerciseAssessment {
        verdict,
        attempts: count(|item| item.attempts),
        mistakes: count(|item| item.mistakes),
        hints: count(|item| item.hints),
        assisted: evidence.iter().any(|item| item.assisted),
        item_evidence: evidence.to_vec(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn provided_prefix_never_counts_as_learner_attempts_or_independent_correctness() {
        let item = WritingObservation {
            prefilled: 5,
            independently_drawn: 5,
            accepted_attempts: 5,
            ..WritingObservation::default()
        }
        .evidence('意');
        assert_eq!(item.attempts, 5);
        assert_eq!(item.mistakes, 0);
        assert!(item.assisted);
        assert!(!item.recognition_validated);
        assert_eq!(item.verdict, ExerciseVerdict::PartiallyCorrect);
        assert!(item.valid());
    }

    #[test]
    fn summary_preserves_rejections_and_assisted_completion() {
        let first = WritingObservation {
            independently_drawn: 4,
            accepted_attempts: 4,
            ..WritingObservation::default()
        }
        .evidence('学');
        assert_eq!(first.verdict, ExerciseVerdict::Correct);
        let second = WritingObservation {
            prefilled: 3,
            rejected_attempts: 6,
            automatic_assistance: 2,
            demonstrations: 1,
            ..WritingObservation::default()
        }
        .evidence('习');
        assert_eq!(second.verdict, ExerciseVerdict::Incorrect);
        let result = summarize(&[first, second]).unwrap();
        assert_eq!(result.verdict, ExerciseVerdict::PartiallyCorrect);
        assert_eq!(result.attempts, 10);
        assert_eq!(result.mistakes, 6);
        assert_eq!(result.hints, 3);
        assert!(result.assisted);
        assert!(result.valid());
        assert!(summarize(&[]).is_none());
    }
}
