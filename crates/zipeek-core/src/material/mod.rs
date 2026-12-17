mod analysis;
mod collection;
mod derivation;
mod identity;
pub mod mandarin;
mod sentence;
mod span;
mod validated;
mod world;
mod written_form;

pub use span::TextSpan;
pub use world::*;
pub use written_form::*;

pub use analysis::*;
pub use collection::{Collection, CollectionError};
pub use derivation::{DerivationKey, SentenceDerivation};
pub use identity::{MaterialId, MaterialKind, Revision, SentenceId, SentenceSetId};
pub use sentence::{SentenceDraft, SentenceDraftError};
pub use validated::*;

pub type SentenceSet = Collection<SentenceSetId, SentenceId>;
