use std::collections::BTreeSet;

use zipeek_core::Word;

use super::WordQueryService;
use crate::dictionary::DictionaryMeaning;
use crate::platform::database::queries::DbError;

use super::BrowseRelation;

#[derive(Clone, Debug, PartialEq)]
pub struct WordSpotlightData {
    pub word: Word,
    pub meanings: Vec<DictionaryMeaning>,
    pub relations: Vec<BrowseRelation>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WordSpotlightSelection {
    Daily(u32),
    Random,
}

#[derive(Debug, thiserror::Error)]
pub enum WordSpotlightError {
    #[error("The dictionary contains no HSK words")]
    EmptyDictionary,
    #[error("Selected word is unavailable")]
    WordUnavailable,
    #[error("Random word selection failed: {0}")]
    Random(getrandom::Error),
    #[error(transparent)]
    Query(#[from] DbError),
}

impl WordQueryService {
    pub async fn spotlight(
        &self,
        selection: WordSpotlightSelection,
    ) -> Result<WordSpotlightData, WordSpotlightError> {
        let exclusions = BTreeSet::new();
        let count = self.count_words(&exclusions).await?;
        if count == 0 {
            return Err(WordSpotlightError::EmptyDictionary);
        }
        let offset = match selection {
            WordSpotlightSelection::Daily(day) => day % count,
            WordSpotlightSelection::Random => {
                let mut bytes = [0_u8; 4];
                getrandom::fill(&mut bytes).map_err(WordSpotlightError::Random)?;
                u32::from_le_bytes(bytes) % count
            }
        };
        let word = self
            .word_at_offset(offset, &exclusions)
            .await?
            .ok_or(WordSpotlightError::WordUnavailable)?;
        let mut meanings = self.meanings(word.id).await?;
        if meanings.is_empty() {
            if let Some(definition) = self
                .display_definition(word.id)
                .await?
                .filter(|definition| !definition.trim().is_empty())
            {
                meanings.push(DictionaryMeaning {
                    sense_order: 1,
                    definition,
                    categories: Vec::new(),
                    qualifiers: Vec::new(),
                });
            }
        }
        let relations = self.relations(word.id).await?;
        Ok(WordSpotlightData {
            word,
            meanings,
            relations,
        })
    }
}
