use thiserror::Error;

#[derive(Debug, Error)]
pub(super) enum GenerationError {
    #[error("No generator is registered for this exercise")]
    UnsupportedExercise,

    #[error("Select an AI model in Settings before preparing this exercise")]
    MissingModel,

    #[error("{0}")]
    Workflow(String),

    #[error("Generated content failed validation: {0}")]
    InvalidOutput(String),

    #[error("Could not serialize generated exercise: {0}")]
    Serialization(#[from] serde_json::Error),
}
