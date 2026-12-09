use yew_icons::IconData;

use zipeek_application::practice::session::{ExerciseReadiness, PracticeStep};
use zipeek_pedagogy::learning::assessment::{ExerciseOutcome, ExerciseVerdict};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StepStatus {
    Correct,
    Partial,
    Incorrect,
    Scored,
    Completed,
    Skipped,
    Current,
    Upcoming,
    Preparing,
    Unavailable,
}

impl StepStatus {
    pub fn for_step(step: &PracticeStep, current: bool) -> Self {
        if let Some(outcome) = &step.outcome {
            return match outcome.verdict() {
                Some(ExerciseVerdict::Correct) => Self::Correct,
                Some(ExerciseVerdict::PartiallyCorrect) => Self::Partial,
                Some(ExerciseVerdict::Incorrect) => Self::Incorrect,
                None => match outcome {
                    ExerciseOutcome::Skipped => Self::Skipped,
                    ExerciseOutcome::Scored { .. } => Self::Scored,
                    _ => Self::Completed,
                },
            };
        }
        match &step.readiness {
            ExerciseReadiness::Unavailable(_) | ExerciseReadiness::Failed(_) => Self::Unavailable,
            ExerciseReadiness::NeedsGeneration
            | ExerciseReadiness::Queued
            | ExerciseReadiness::Generating => Self::Preparing,
            ExerciseReadiness::Ready if current => Self::Current,
            ExerciseReadiness::Ready => Self::Upcoming,
        }
    }

    pub fn presentation(
        self,
    ) -> (
        &'static str,
        IconData,
        &'static str,
        &'static str,
        &'static str,
    ) {
        match self {
            Self::Correct => (
                "Correct",
                IconData::LUCIDE_CHECK,
                "text-practice-correct",
                "bg-practice-correct",
                "correct",
            ),
            Self::Partial => (
                "Partially correct",
                IconData::LUCIDE_MINUS,
                "text-practice-partial",
                "bg-practice-partial",
                "partial",
            ),
            Self::Incorrect => (
                "Incorrect",
                IconData::LUCIDE_X,
                "text-practice-incorrect",
                "bg-practice-incorrect",
                "incorrect",
            ),
            Self::Scored => (
                "Scored",
                IconData::LUCIDE_CHECK,
                "text-ink",
                "bg-muted",
                "scored",
            ),
            Self::Completed => (
                "Completed without assessment",
                IconData::LUCIDE_CHECK,
                "text-ink",
                "bg-muted",
                "completed",
            ),
            Self::Skipped => (
                "Skipped",
                IconData::LUCIDE_ARROW_RIGHT,
                "text-muted",
                "bg-line",
                "skipped",
            ),
            Self::Current => (
                "Current exercise",
                IconData::LUCIDE_CIRCLE_DOT,
                "text-accent",
                "bg-brand-action",
                "current",
            ),
            Self::Upcoming => (
                "Upcoming",
                IconData::LUCIDE_CLOCK,
                "text-muted",
                "bg-raised",
                "upcoming",
            ),
            Self::Preparing => (
                "Awaiting preparation",
                IconData::LUCIDE_REFRESH_CW,
                "text-muted",
                "bg-line",
                "preparing",
            ),
            Self::Unavailable => (
                "Unavailable",
                IconData::LUCIDE_ALERT_TRIANGLE,
                "text-practice-incorrect",
                "bg-line",
                "unavailable",
            ),
        }
    }
}
