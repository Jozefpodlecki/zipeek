use super::icon_pairs::IconPairCatalogue;
use super::{
    CatalogueError, CatalogueRadical, CatalogueVocabulary, IconPairIdentity, SimulatorCatalogue,
};
use crate::ScenarioConfiguration;

pub struct SimulatorCatalogueBuilder<'a> {
    configuration: &'a ScenarioConfiguration,
    vocabulary: Option<Vec<CatalogueVocabulary>>,
    hanzi: Option<Vec<String>>,
    grammar: Option<Vec<(String, String)>>,
    radicals: Option<Vec<CatalogueRadical>>,
}

impl<'a> SimulatorCatalogueBuilder<'a> {
    pub fn new(configuration: &'a ScenarioConfiguration) -> Self {
        Self {
            configuration,
            vocabulary: None,
            hanzi: None,
            grammar: None,
            radicals: None,
        }
    }

    pub fn vocabulary(
        &mut self,
        vocabulary: Vec<CatalogueVocabulary>,
    ) -> Result<(), CatalogueError> {
        SimulatorCatalogue::validate_count(
            "vocabulary",
            self.configuration.vocabulary_items,
            vocabulary.len(),
        )?;
        self.vocabulary = Some(vocabulary);
        Ok(())
    }

    pub fn hanzi(&mut self, hanzi: Vec<String>) -> Result<(), CatalogueError> {
        SimulatorCatalogue::validate_count("hanzi", self.configuration.hanzi_items, hanzi.len())?;
        for (index, character) in hanzi.iter().enumerate() {
            if character.chars().count() != 1 || character.trim().is_empty() {
                return Err(CatalogueError::InvalidIdentity {
                    subject: "hanzi",
                    index,
                    value: character.clone(),
                });
            }
        }
        self.hanzi = Some(hanzi);
        Ok(())
    }

    pub fn grammar(&mut self, grammar: Vec<(String, String)>) -> Result<(), CatalogueError> {
        SimulatorCatalogue::validate_count(
            "grammar",
            self.configuration.grammar_items,
            grammar.len(),
        )?;
        for (index, (id, label)) in grammar
            .iter()
            .take(self.configuration.grammar_items)
            .enumerate()
        {
            if id.trim().is_empty() || label.trim().is_empty() {
                return Err(CatalogueError::InvalidIdentity {
                    subject: "grammar",
                    index,
                    value: format!("{id}: {label}"),
                });
            }
        }
        self.grammar = Some(grammar);
        Ok(())
    }

    pub fn radicals(&mut self, radicals: Vec<CatalogueRadical>) -> Result<(), CatalogueError> {
        SimulatorCatalogue::validate_count(
            "radical",
            self.configuration.radical_items,
            radicals.len(),
        )?;
        for (index, radical) in radicals.iter().enumerate() {
            if !(1..=214).contains(&radical.radical_number)
                || radical.radical_glyph.trim().is_empty()
            {
                return Err(CatalogueError::InvalidIdentity {
                    subject: "radical",
                    index,
                    value: format!("{}: {}", radical.radical_number, radical.radical_glyph),
                });
            }
        }
        self.radicals = Some(radicals);
        Ok(())
    }

    pub fn finish(
        self,
        icon_words: Vec<IconPairIdentity>,
    ) -> Result<SimulatorCatalogue, CatalogueError> {
        Ok(SimulatorCatalogue::new(
            self.vocabulary.ok_or(CatalogueError::Incomplete)?,
            self.hanzi.ok_or(CatalogueError::Incomplete)?,
            self.grammar.ok_or(CatalogueError::Incomplete)?,
            self.radicals.ok_or(CatalogueError::Incomplete)?,
            IconPairCatalogue::prepare(icon_words)?,
        ))
    }
}
