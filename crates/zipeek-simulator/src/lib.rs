mod cancellation;
mod catalog;
mod distribution;
mod error;
mod events;
pub mod games;
mod knowledge_preview;
mod learner;
mod projection;
mod random;
mod recognition;
mod rehearsal;
mod scenario;

pub use cancellation::CancellationToken;
pub use catalog::{
    ActivityDistribution, ActivityPolicy, EXERCISES, Exercise, GAMES, Game, GrammarPolicy,
    HanziPolicy, PracticeDomain, RadicalPolicy, VocabularyPolicy,
};
pub use distribution::{StageAllocation, StageDistribution};
pub use error::{ScenarioBuildError, ScenarioConfigError};
pub use events::{
    EventSequence, GameCompleted, PracticeCompleted, SimulationEvent, SimulationEventKind,
};
pub use games::{GameResult, GameStyle};
pub use knowledge_preview::{KnowledgePreview, KnowledgePreviewRow};
pub use projection::{RecognitionProgress, RecognitionProjection, project as project_recognition};
pub use random::{RandomDomain, SimulationRng};
pub use recognition::{
    RecognitionAttemptSimulator, RecognitionOutcome, RecognitionScheduler,
    WeightedRecognitionAttempts,
};
pub use scenario::{
    AdvanceOptions, AdvanceReport, LearningSubject, Scenario, ScenarioBuilder,
    ScenarioConfiguration, SimulatedActivity, SimulatedAttempt, SimulatedSession, generate, verify,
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
