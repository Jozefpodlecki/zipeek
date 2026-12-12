mod cancellation;
mod catalog;
mod distribution;
mod error;
mod events;
pub mod games;
mod learner;
mod random;
mod reporting;
mod scenario;
mod scheduling;

#[cfg(feature = "resolved-catalogue")]
mod resolved_catalogue;
pub use reporting::{
    ActivityOutcome, KnowledgePreview, KnowledgePreviewRow, RecognitionProgress,
    RecognitionProjection, ScenarioReport, project_recognition,
};
#[cfg(feature = "resolved-catalogue")]
pub use resolved_catalogue::{
    CatalogueError, CatalogueRadical, CatalogueVocabulary, IconPairIdentity, SimulatorCatalogue,
    SimulatorCatalogueBuilder,
};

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
pub use random::{RandomDomain, SimulationRng};
pub use scenario::{
    AdvanceOptions, AdvanceReport, GenerationObserver, GenerationOperation, LearningSubject,
    Scenario, ScenarioBuilder, ScenarioConfiguration, SimulatedActivity, SimulatedAttempt,
    SimulatedSession, generate, generate_scenario, verify,
};
pub use scheduling::{
    RecognitionAttemptSimulator, RecognitionOutcome, RecognitionScheduler,
    WeightedRecognitionAttempts,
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
