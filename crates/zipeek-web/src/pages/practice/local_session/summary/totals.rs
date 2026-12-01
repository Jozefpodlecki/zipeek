use crate::services::practice_session_store::{ExerciseOutcome, ExerciseVerdict};

#[derive(Default, Debug, PartialEq, Eq)]
pub(super) struct SummaryTotals {
    pub(super) completed: usize,
    pub(super) skipped: usize,
    pub(super) correct: usize,
    pub(super) partial: usize,
    pub(super) incorrect: usize,
    pub(super) mistakes: u64,
    pub(super) mistake_reports: usize,
}

impl SummaryTotals {
    pub(super) fn from_outcomes<'a>(
        outcomes: impl IntoIterator<Item = &'a ExerciseOutcome>,
    ) -> Self {
        let mut totals = Self::default();
        for outcome in outcomes {
            if !outcome.is_completed() {
                totals.skipped += 1;
                continue;
            }
            totals.completed += 1;
            match outcome.verdict() {
                Some(ExerciseVerdict::Correct) => totals.correct += 1,
                Some(ExerciseVerdict::PartiallyCorrect) => totals.partial += 1,
                Some(ExerciseVerdict::Incorrect) => totals.incorrect += 1,
                None => {}
            }
            if let ExerciseOutcome::Assessed(assessment) = outcome {
                totals.mistakes += u64::from(assessment.mistakes);
                totals.mistake_reports += 1;
            }
        }
        totals
    }

    pub(super) fn assessed(&self) -> usize {
        self.correct + self.partial + self.incorrect
    }

    pub(super) fn verdict_width(&self, count: usize) -> f64 {
        if self.assessed() == 0 {
            0.0
        } else {
            100.0 * count as f64 / self.assessed() as f64
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::practice_session_store::{
        AssessmentCapability, AssessmentEvidence, ExerciseAssessment,
    };

    #[test]
    fn persisted_retry_mistakes_are_summed_once_without_changing_verdicts() {
        let mut retried = ExerciseAssessment::binary(true);
        retried.attempts = 7;
        retried.mistakes = 3;
        retried.item_evidence.push(AssessmentEvidence {
            item: None, recognition_validated: false, capability: AssessmentCapability::VocabularyMeaningMatching,
            target: "word".to_owned(),
            verdict: ExerciseVerdict::PartiallyCorrect,
            attempts: 7,
            mistakes: 3,
            hints: 0,
            assisted: false,
        });
        let outcomes = vec![
            ExerciseOutcome::Assessed(retried),
            ExerciseOutcome::Assessed(ExerciseAssessment::binary(false)),
        ];
        let encoded = serde_json::to_string(&outcomes).unwrap();
        let restored: Vec<ExerciseOutcome> = serde_json::from_str(&encoded).unwrap();
        let totals = SummaryTotals::from_outcomes(&restored);
        assert_eq!(
            (totals.completed, totals.correct, totals.incorrect),
            (2, 1, 1)
        );
        assert_eq!((totals.mistakes, totals.mistake_reports), (4, 2));
        assert_eq!(totals.verdict_width(totals.correct), 50.0);
    }

    #[test]
    fn mixed_outcomes_keep_missing_evidence_and_skips_distinct() {
        let mut partial = ExerciseAssessment::binary(false);
        partial.verdict = ExerciseVerdict::PartiallyCorrect;
        let outcomes = [
            ExerciseOutcome::Assessed(partial),
            ExerciseOutcome::Completed,
            ExerciseOutcome::Skipped,
        ];
        let totals = SummaryTotals::from_outcomes(&outcomes);
        assert_eq!(
            (totals.completed, totals.skipped, totals.partial),
            (2, 1, 1)
        );
        assert_eq!((totals.mistakes, totals.mistake_reports), (1, 1));
        let unreported = SummaryTotals::from_outcomes([&ExerciseOutcome::Completed]);
        assert_eq!(unreported.mistake_reports, 0);
        assert_eq!(unreported.assessed(), 0);
        assert_eq!(unreported.verdict_width(0), 0.0);
    }

    #[test]
    fn large_session_counts_do_not_overflow_individual_assessment_fields() {
        let mut assessment = ExerciseAssessment::binary(false);
        assessment.attempts = u16::MAX;
        assessment.mistakes = u16::MAX;
        let outcomes = vec![ExerciseOutcome::Assessed(assessment); 1000];
        assert_eq!(SummaryTotals::from_outcomes(&outcomes).mistakes, 65_535_000);
    }
}

