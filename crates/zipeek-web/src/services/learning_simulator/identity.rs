use thiserror::Error;
use zipeek_core::Word;

use crate::services::database::{DbError, WordQueryService};

use zipeek_simulator::{LearningSubject, ScenarioConfiguration, SimulatedAttempt};

#[derive(Debug, Error)]
pub enum CatalogueError {
    #[error(transparent)]
    Database(#[from] DbError),
    #[error("Dictionary has {available} eligible {subject} items, but the simulator requires {requested}")]
    InsufficientItems {
        subject: &'static str,
        available: usize,
        requested: usize,
    },
    #[error("Simulated {subject} item index {index} is outside the resolved catalogue")]
    UnknownItem { subject: &'static str, index: usize },
}

pub struct SimulatorCatalogue {
    vocabulary: Vec<Word>,
    hanzi: Vec<String>,
}

impl SimulatorCatalogue {
    pub async fn load(
        queries: &WordQueryService,
        configuration: &ScenarioConfiguration,
    ) -> Result<Self, CatalogueError> {
        let vocabulary = if configuration.vocabulary_items > 0 {
            queries.simulator_vocabulary(configuration.vocabulary_items).await?
        } else {
            Vec::new()
        };
        let hanzi = if configuration.hanzi_items > 0 {
            queries
                .simulator_characters(configuration.hanzi_items)
                .await?
                .into_iter()
                .map(|row| row.character)
                .collect()
        } else {
            Vec::new()
        };
        Self::validate_count("vocabulary", configuration.vocabulary_items, vocabulary.len())?;
        Self::validate_count("hanzi", configuration.hanzi_items, hanzi.len())?;
        Ok(Self { vocabulary, hanzi })
    }

    fn validate_count(
        subject: &'static str,
        requested: usize,
        available: usize,
    ) -> Result<(), CatalogueError> {
        if available < requested {
            return Err(CatalogueError::InsufficientItems {
                subject,
                available,
                requested,
            });
        }
        Ok(())
    }

    #[cfg(test)]
    pub fn for_tests(vocabulary: Vec<String>, hanzi: Vec<String>) -> Self {
        let vocabulary = vocabulary
            .into_iter()
            .enumerate()
            .map(|(index, simplified)| Word {
                id: zipeek_core::WordId::try_from(index as i64 + 1).unwrap(),
                simplified,
                traditional: None,
                pinyin: String::new(),
                pinyin_numeric: None,
                english: None,
                part_of_speech: Vec::new(),
                hsk2_level: None,
                hsk3_level: None,
                frequency: None,
            })
            .collect();
        Self { vocabulary, hanzi }
    }

    pub fn assessed_target(&self, attempt: &SimulatedAttempt) -> Result<Option<&str>, CatalogueError> {
        match attempt.subject {
            LearningSubject::Vocabulary => self
                .vocabulary
                .get(attempt.item_index)
                .map(|word| Some(word.simplified.as_str()))
                .ok_or(CatalogueError::UnknownItem {
                    subject: "vocabulary",
                    index: attempt.item_index,
                }),
            LearningSubject::Hanzi => self
                .hanzi
                .get(attempt.item_index)
                .map(|character| Some(character.as_str()))
                .ok_or(CatalogueError::UnknownItem {
                    subject: "hanzi",
                    index: attempt.item_index,
                }),
            LearningSubject::Radical | LearningSubject::Grammar => Ok(None),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn insufficient_catalogue_fails_instead_of_reusing_an_item() {
        assert!(matches!(
            SimulatorCatalogue::validate_count("hanzi", 4000, 3000),
            Err(CatalogueError::InsufficientItems { requested: 4000, available: 3000, .. }),
        ));
    }

    #[test]
    fn unmapped_radicals_and_grammar_do_not_claim_item_assessments() {
        let catalogue = SimulatorCatalogue { vocabulary: Vec::new(), hanzi: Vec::new() };
        let attempt = SimulatedAttempt {
            subject: LearningSubject::Grammar,
            item_index: 0,
            exercise_id: "matching",
            correct: true,
            qualifying_recognition: false,
        };
        assert_eq!(catalogue.assessed_target(&attempt).unwrap(), None);
    }
}
