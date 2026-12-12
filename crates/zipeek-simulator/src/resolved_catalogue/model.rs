use super::CatalogueError;
use super::icon_pairs::IconPairCatalogue;
use super::study_sets::study_sets;
use crate::{LearningSubject, SimulatedAttempt};
use zipeek_core::WordId;
use zipeek_pedagogy::learning::LearningItem;
use zipeek_pedagogy::learning::games::GameResult;
use zipeek_pedagogy::learning::study_sets::CharacterStudySet;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CatalogueVocabulary {
    pub id: WordId,
    pub headword: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CatalogueRadical {
    pub radical_number: i32,
    pub radical_glyph: String,
}

pub struct SimulatorCatalogue {
    vocabulary: Vec<CatalogueVocabulary>,
    hanzi: Vec<String>,
    grammar: Vec<(String, String)>,
    radicals: Vec<CatalogueRadical>,
    icon_pairs: IconPairCatalogue,
}

impl SimulatorCatalogue {
    pub(super) fn new(
        vocabulary: Vec<CatalogueVocabulary>,
        hanzi: Vec<String>,
        grammar: Vec<(String, String)>,
        radicals: Vec<CatalogueRadical>,
        icon_pairs: IconPairCatalogue,
    ) -> Self {
        Self {
            vocabulary,
            hanzi,
            grammar,
            radicals,
            icon_pairs,
        }
    }

    pub fn study_sets(&self, seed: u64) -> Vec<CharacterStudySet> {
        study_sets(seed, &self.hanzi, &self.radicals)
    }

    pub fn game_result(
        &self,
        seed: u64,
        sequence: usize,
        result: &GameResult,
    ) -> Result<GameResult, String> {
        match result {
            GameResult::IconPairs(round) => self.icon_pairs.resolve(seed, sequence, round),
            _ => Ok(result.clone()),
        }
    }

    pub(super) fn validate_count(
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

    pub fn learning_item(
        &self,
        attempt: &SimulatedAttempt,
    ) -> Result<LearningItem, CatalogueError> {
        match attempt.subject {
            LearningSubject::Vocabulary => self
                .vocabulary
                .get(attempt.item_index)
                .map(|word| LearningItem::Vocabulary(word.id.as_i32())),
            LearningSubject::Hanzi => self
                .hanzi
                .get(attempt.item_index)
                .and_then(|value| value.chars().next())
                .map(LearningItem::Hanzi),
            LearningSubject::Radical => self
                .radicals
                .get(attempt.item_index)
                .and_then(|radical| u16::try_from(radical.radical_number).ok())
                .map(LearningItem::Radical),
            LearningSubject::Grammar => self
                .grammar
                .get(attempt.item_index)
                .map(|(id, _)| LearningItem::Grammar(id.clone())),
        }
        .ok_or(CatalogueError::UnknownItem {
            subject: attempt.subject.label(),
            index: attempt.item_index,
        })
    }
    pub fn assessed_target(
        &self,
        attempt: &SimulatedAttempt,
    ) -> Result<Option<&str>, CatalogueError> {
        match attempt.subject {
            LearningSubject::Vocabulary => self
                .vocabulary
                .get(attempt.item_index)
                .map(|word| Some(word.headword.as_str()))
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
            LearningSubject::Radical => self
                .radicals
                .get(attempt.item_index)
                .map(|radical| Some(radical.radical_glyph.as_str()))
                .ok_or(CatalogueError::UnknownItem {
                    subject: "radical",
                    index: attempt.item_index,
                }),
            LearningSubject::Grammar => self
                .grammar
                .get(attempt.item_index)
                .map(|(_, label)| Some(label.as_str()))
                .ok_or(CatalogueError::UnknownItem {
                    subject: "grammar",
                    index: attempt.item_index,
                }),
        }
    }
}
