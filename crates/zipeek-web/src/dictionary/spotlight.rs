use std::collections::BTreeSet;

use zipeek_core::WordId;

use super::WordQueryService;
use crate::dictionary::{DictionaryEntrySummary, DictionaryMeaning, LexicalCriteria};
use crate::platform::database::queries::DbError;

use super::BrowseRelation;

#[derive(Clone, Debug, PartialEq)]
pub struct WordSpotlightData {
    pub entry: DictionaryEntrySummary,
    pub meanings: Vec<DictionaryMeaning>,
    pub relations: Vec<BrowseRelation>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WordSpotlightSelection {
    Daily(u32),
    Discover(LexicalCriteria),
}

#[derive(Debug, thiserror::Error)]
pub enum WordSpotlightError {
    #[error("The dictionary contains no HSK words")]
    EmptyDictionary,
    #[error("Selected word is unavailable")]
    WordUnavailable,
    #[error("No dictionary entries match these filters")]
    EmptySelection,
    #[error(transparent)]
    Query(#[from] DbError),
}

impl WordQueryService {
    pub async fn spotlight(
        &self,
        selection: WordSpotlightSelection,
        previous: Option<WordId>,
    ) -> Result<WordSpotlightData, WordSpotlightError> {
        let word = match selection {
            WordSpotlightSelection::Daily(day) => {
                let exclusions = BTreeSet::new();
                let count = self.count_words(&exclusions).await?;
                if count == 0 {
                    return Err(WordSpotlightError::EmptyDictionary);
                }
                self.word_at_offset(day % count, &exclusions)
                    .await?
                    .ok_or(WordSpotlightError::WordUnavailable)?
            }
            WordSpotlightSelection::Discover(criteria) => self
                .random_lexical_word(&criteria, None, previous)
                .await?
                .ok_or(WordSpotlightError::EmptySelection)?,
        };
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
        let entry = self.entry_summary(word).await?;
        Ok(WordSpotlightData {
            entry,
            meanings,
            relations,
        })
    }
}
