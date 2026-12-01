mod cancellation;
mod catalog;
mod error;
mod distribution;
mod random;
mod recognition;
mod learner;
mod events;
pub mod games;
mod projection;
mod scenario;

pub use cancellation::CancellationToken;
pub use catalog::{
    ActivityDistribution, ActivityPolicy, Exercise, Game, GrammarPolicy, HanziPolicy,
    PracticeDomain, RadicalPolicy, VocabularyPolicy, EXERCISES, GAMES,
};
pub use distribution::{StageAllocation, StageDistribution};
pub use random::{RandomDomain, SimulationRng};
pub use recognition::{RecognitionAttemptSimulator, RecognitionOutcome, RecognitionScheduler, WeightedRecognitionAttempts};
pub use error::{ScenarioBuildError, ScenarioConfigError};
pub use events::{EventSequence, GameCompleted, PracticeCompleted, SimulationEvent, SimulationEventKind};
pub use games::{GameResult, GameStyle};
pub use projection::{RecognitionProgress, RecognitionProjection, project as project_recognition};
pub use scenario::{
    AdvanceOptions, AdvanceReport, LearningSubject, Scenario, ScenarioBuilder,
    ScenarioConfiguration, SimulatedActivity, SimulatedAttempt, SimulatedSession,
    generate, verify,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn game_catalogue_round_trips() {
        for game in GAMES {
            assert_eq!(Game::from_slug(game.slug()), Some(game));
        }
    }

    #[test]
    fn exercise_catalogue_round_trips() {
        for exercise in EXERCISES {
            assert_eq!(Exercise::from_slug(exercise.slug()), Some(exercise));
        }
    }
}
