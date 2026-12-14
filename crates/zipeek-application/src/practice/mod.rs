mod generation_retry;
pub use generation_retry::GenerationRetryPolicy;
mod configuration;
mod contextual_visual;
mod generated;
mod image_source;
pub use contextual_visual::{
    ContextualCandidate, ContextualScene, contextual_admission, contextual_candidates,
    wants_contextual_scene,
};
pub use image_source::{ExternalImageUrl, ImageId, ImageSource, ImageSourceError};
mod sources;

pub use configuration::*;
pub use generated::{GeneratedImageChoice, GeneratedInstance, GeneratedInstanceError};
pub use sources::*;

mod generation_diagnostics;
pub mod session;
pub use generation_diagnostics::{
    GenerationAttemptSummary, GenerationError, GenerationFailure, GenerationStage, GenerationTrace,
};
pub mod observations;

mod sentence_material;
pub use sentence_material::{prepare_saved_translation, sentence_vocabulary};

mod generation_configuration;
pub use generation_configuration::{
    MAX_SENTENCE_TARGETS, SentenceComplexity, SentenceTarget, TargetVocabulary,
};

pub use zipeek_exercises::material::PracticeMaterial;

mod material_storage;
pub use material_storage::restore_profile_material;

mod material_resolution;
pub use material_resolution::{
    ExerciseCandidateAvailability, MaterialResolution, MaterialValidationFailure,
    VocabularyPopulation,
};

#[cfg(test)]
mod material_regressions;

pub mod setup_flow;
