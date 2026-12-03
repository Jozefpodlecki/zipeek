use crate::practice::session_store::ExerciseOutcome;
use crate::practice::session_store::ExerciseVerdict;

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


