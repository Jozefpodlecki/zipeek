mod analysis;
mod collection;
mod derivation;
mod identity;
mod sentence;
mod validated;
mod world;

pub use world::*;

pub use analysis::{GrammarObservation, SentenceAnalysis, VocabularyObservation};
pub use collection::{Collection, CollectionError};
pub use derivation::{DerivationKey, SentenceDerivation};
pub use identity::{MaterialId, MaterialKind, Revision, SentenceId, SentenceSetId};
pub use sentence::{SentenceDraft, SentenceDraftError};
pub use validated::{
    Acceptability, SentenceMaterial, SentenceOrigin, SentenceValidationError, ValidatedSentence,
};

pub type SentenceSet = Collection<SentenceSetId, SentenceId>;
