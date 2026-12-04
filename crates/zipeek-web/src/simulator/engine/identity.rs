use crate::courses::CourseRadical;
use thiserror::Error;
use zipeek_core::Word;

use crate::courses::CourseRepository;
use crate::platform::database::queries::DbError;
use crate::simulator::{SimulatorCharacter, SimulatorRepository};

use zipeek_simulator::{LearningSubject, ScenarioConfiguration, SimulatedAttempt};

#[derive(Debug, Error)]
pub enum CatalogueError {
    #[error(transparent)]
    Database(#[from] DbError),
    #[error(
        "Dictionary has {available} eligible {subject} items, but the simulator requires {requested}"
    )]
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
    grammar: Vec<(String, String)>,
    radicals: Vec<CourseRadical>,
}

impl SimulatorCatalogue {
    pub async fn load(
        queries: &SimulatorRepository,
        courses: &CourseRepository,
        configuration: &ScenarioConfiguration,
    ) -> Result<Self, CatalogueError> {
        let vocabulary = if configuration.vocabulary_items > 0 {
            queries
                .simulator_vocabulary(configuration.vocabulary_items)
                .await?
        } else {
            Vec::new()
        };
        let hanzi = if configuration.hanzi_items > 0 {
            queries
                .simulator_characters(configuration.hanzi_items)
                .await?
                .into_iter()
                .map(|row: SimulatorCharacter| row.character)
                .collect()
        } else {
            Vec::new()
        };
        Self::validate_count(
            "vocabulary",
            configuration.vocabulary_items,
            vocabulary.len(),
        )?;
        Self::validate_count("hanzi", configuration.hanzi_items, hanzi.len())?;
        let grammar = if configuration.grammar_items > 0 {
            courses
                .grammar_catalogue()
                .await?
                .into_iter()
                .map(|row| (row.learning_id(), row.label))
                .collect::<Vec<_>>()
        } else {
            Vec::new()
        };
        Self::validate_count("grammar", configuration.grammar_items, grammar.len())?;
        let radicals = queries
            .simulator_radicals(configuration.radical_items)
            .await?;
        Self::validate_count("radical", configuration.radical_items, radicals.len())?;
        Ok(Self {
            vocabulary,
            hanzi,
            grammar,
            radicals,
        })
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

    pub fn study_sets(
        &self,
        seed: u64,
    ) -> Vec<zipeek_pedagogy::learning::study_sets::CharacterStudySet> {
        use zipeek_pedagogy::learning::study_sets::{CharacterStudySet, StudyItem, StudyKind};
        let characters = self
            .hanzi
            .iter()
            .map(|character| StudyItem {
                identity: character.clone(),
                glyph: character.clone(),
                answer: format!("Character {character}"),
            })
            .collect::<Vec<_>>();
        let radicals = self
            .radicals
            .iter()
            .map(|radical| StudyItem {
                identity: radical.radical_number.to_string(),
                glyph: radical.radical_glyph.clone(),
                answer: format!("Radical {}", radical.radical_number),
            })
            .collect::<Vec<_>>();
        [
            (StudyKind::Character, characters),
            (StudyKind::Radical, radicals),
        ]
        .into_iter()
        .flat_map(|(kind, items)| {
            items
                .chunks(100)
                .enumerate()
                .map(|(index, items)| CharacterStudySet {
                    id: format!(
                        "sim-{seed:016x}-{}-{index}",
                        if kind == StudyKind::Character {
                            "characters"
                        } else {
                            "radicals"
                        }
                    ),
                    title: format!(
                        "{} study set {}",
                        if kind == StudyKind::Character {
                            "Character"
                        } else {
                            "Radical"
                        },
                        index + 1
                    ),
                    kind,
                    items: items.to_vec(),
                })
                .collect::<Vec<_>>()
        })
        .collect()
    }
    pub fn learning_item(
        &self,
        attempt: &SimulatedAttempt,
    ) -> Result<zipeek_pedagogy::learning::LearningItem, CatalogueError> {
        use zipeek_pedagogy::learning::LearningItem;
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
