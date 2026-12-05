use std::num::NonZeroU32;

use super::{Revision, SentenceId, SentenceMaterial};

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SentenceDerivation {
    Analysis,
    Transformation { grammar_pattern_id: u16 },
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DerivationKey {
    pub sentence_id: SentenceId,
    pub sentence_revision: Revision,
    pub operation: SentenceDerivation,
    pub schema_version: NonZeroU32,
}

impl DerivationKey {
    pub fn new(
        sentence: &SentenceMaterial,
        operation: SentenceDerivation,
        schema_version: NonZeroU32,
    ) -> Self {
        Self {
            sentence_id: sentence.id().clone(),
            sentence_revision: sentence.revision(),
            operation,
            schema_version,
        }
    }

    pub fn matches_revision(&self, sentence: &SentenceMaterial) -> bool {
        &self.sentence_id == sentence.id() && self.sentence_revision == sentence.revision()
    }
}
