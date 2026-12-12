use super::SimulatorRepository;
use crate::dictionary::DbError;
use crate::materials::MaterialRepository;
use thiserror::Error;
use zipeek_simulator::ScenarioConfiguration;
use zipeek_simulator::{
    CatalogueError, CatalogueRadical, CatalogueVocabulary, IconPairIdentity, SimulatorCatalogue,
    SimulatorCatalogueBuilder,
};

#[derive(Debug, Error)]
pub enum CatalogueLoadError {
    #[error("Cannot load {subject} catalogue: {source}")]
    Database {
        subject: &'static str,
        #[source]
        source: DbError,
    },
    #[error(transparent)]
    Invalid(#[from] CatalogueError),
}

impl SimulatorRepository {
    pub async fn load_catalogue(
        &self,
        courses: &MaterialRepository,
        configuration: &ScenarioConfiguration,
        icon_words: Vec<IconPairIdentity>,
    ) -> Result<SimulatorCatalogue, CatalogueLoadError> {
        let mut builder = SimulatorCatalogueBuilder::new(configuration);
        let vocabulary = if configuration.vocabulary_items > 0 {
            self.simulator_vocabulary(configuration.vocabulary_items)
                .await
                .map_err(|source| CatalogueLoadError::Database {
                    subject: "vocabulary",
                    source,
                })?
                .into_iter()
                .map(|word| CatalogueVocabulary {
                    id: word.id,
                    headword: word.headword,
                })
                .collect()
        } else {
            Vec::new()
        };
        builder.vocabulary(vocabulary)?;
        let hanzi = if configuration.hanzi_items > 0 {
            self.simulator_characters(configuration.hanzi_items)
                .await
                .map_err(|source| CatalogueLoadError::Database {
                    subject: "hanzi",
                    source,
                })?
                .into_iter()
                .map(|row| row.character)
                .collect()
        } else {
            Vec::new()
        };
        builder.hanzi(hanzi)?;
        let grammar = if configuration.grammar_items > 0 {
            courses
                .grammar_catalogue()
                .await
                .map_err(|source| CatalogueLoadError::Database {
                    subject: "grammar",
                    source,
                })?
                .into_iter()
                .map(|row| (row.learning_id(), row.label))
                .collect()
        } else {
            Vec::new()
        };
        builder.grammar(grammar)?;
        let radicals = self
            .simulator_radicals(configuration.radical_items)
            .await
            .map_err(|source| CatalogueLoadError::Database {
                subject: "radical",
                source,
            })?
            .into_iter()
            .map(|row| CatalogueRadical {
                radical_number: row.radical_number,
                radical_glyph: row.radical_glyph,
            })
            .collect();
        builder.radicals(radicals)?;
        Ok(builder.finish(icon_words)?)
    }
}
