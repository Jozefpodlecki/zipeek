use zipeek_application::dictionary::BrowseField;
use zipeek_db::dictionary::SENSE_TEXT;
mod detail;
mod glosses;
mod meanings;
pub use detail::{DictionaryEntryDetail, DictionaryRelation, RelationDirection, SenseItemKind};
pub use glosses::LexicalGloss;
mod search;
mod sentence_enrichment;
use serde::Deserialize;
use serde_json::json;
use std::collections::BTreeSet;
use zipeek_core::{HskLevel, HskSystem, Word, WordId};

use crate::dictionary::{Database, DbError};

use zipeek_db::dictionary::vocabulary_sql as sql;

#[derive(Deserialize)]
struct SpotlightCategory {
    category: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct SpotlightDefinition {
    definition: Option<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct CharacterPinyinReading {
    pub character: String,
    pub traditional: String,
    pub pinyin_numeric: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct TextWordReading {
    pub simplified: String,
    pub pinyin_numeric: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct TextReadingCandidates {
    pub words: Vec<TextWordReading>,
    pub characters: Vec<CharacterPinyinReading>,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RelationType {
    Synonym,
    Antonym,
    RelatedTerm,
    SeeAlso,
}

impl RelationType {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Synonym => "Synonym",
            Self::Antonym => "Antonym",
            Self::RelatedTerm => "Related term",
            Self::SeeAlso => "See also",
        }
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct BrowseRelation {
    pub relation_type: RelationType,
    pub target_simplified: String,
    pub source_annotation: String,
}

pub struct DictionaryRepository<'a>(&'a Database);

impl<'a> DictionaryRepository<'a> {
    pub fn new(database: &'a Database) -> Self {
        Self(database)
    }

    pub async fn character_pinyin(
        &self,
        character: char,
    ) -> Result<Vec<CharacterPinyinReading>, DbError> {
        self.0
            .query(sql::CHARACTER_PINYIN, vec![json!(character.to_string())])
            .await
    }

    pub async fn text_reading_candidates(
        &self,
        text: &str,
    ) -> Result<TextReadingCandidates, DbError> {
        let characters: Vec<String> = text
            .chars()
            .filter(|character| ('\u{3400}'..='\u{9fff}').contains(character))
            .map(|character| character.to_string())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        if characters.is_empty() {
            return Ok(TextReadingCandidates::default());
        }
        let character_placeholders = vec!["?"; characters.len()].join(",");
        let characters_rows = self
            .0
            .query(
                &sql::character_readings(&character_placeholders),
                characters
                    .iter()
                    .map(|character| json!(character))
                    .collect(),
            )
            .await?;
        let source: Vec<char> = text.chars().collect();
        let mut fragments = BTreeSet::new();
        for start in 0..source.len() {
            for size in 2..=5 {
                let Some(slice) = source.get(start..start.saturating_add(size)) else {
                    break;
                };
                if slice
                    .iter()
                    .all(|character| ('\u{3400}'..='\u{9fff}').contains(character))
                {
                    fragments.insert(slice.iter().collect::<String>());
                }
            }
        }
        let words = if fragments.is_empty() {
            Vec::new()
        } else {
            let placeholders = vec!["?"; fragments.len()].join(",");
            self.0
                .query(
                    &sql::word_readings(&placeholders),
                    fragments.iter().map(|fragment| json!(fragment)).collect(),
                )
                .await?
        };
        Ok(TextReadingCandidates {
            words,
            characters: characters_rows,
        })
    }

    pub async fn word_relations(&self, word_id: WordId) -> Result<Vec<BrowseRelation>, DbError> {
        self.0
            .query(sql::WORD_RELATIONS, vec![json!(word_id.as_i32())])
            .await
    }

    pub async fn word_display_definition(
        &self,
        word_id: WordId,
    ) -> Result<Option<String>, DbError> {
        let rows: Vec<SpotlightDefinition> = self
            .0
            .query(
                &sql::display_definition(SENSE_TEXT),
                vec![json!(word_id.as_i32())],
            )
            .await?;
        match rows.as_slice() {
            [row] => Ok(row.definition.clone()),
            _ => Err(DbError::Decode(
                "Expected one spotlight definition row".to_owned(),
            )),
        }
    }

    pub async fn word_categories(&self, word_id: WordId) -> Result<Vec<String>, DbError> {
        let rows: Vec<SpotlightCategory> = self
            .0
            .query(sql::WORD_CATEGORIES, vec![json!(word_id.as_i32())])
            .await?;
        Ok(rows.into_iter().map(|row| row.category).collect())
    }

    pub async fn hsk_member_ids(&self, level: HskLevel) -> Result<Vec<WordId>, DbError> {
        #[derive(Deserialize)]
        struct Member {
            id: i32,
        }
        let column = match level.system() {
            HskSystem::Hsk2 => "hsk2_level",
            HskSystem::Hsk3 => "hsk3_level",
        };
        let rows: Vec<Member> = self
            .0
            .query(
                &format!("SELECT DISTINCT id FROM lexical_entry_proficiency_projection WHERE {column} = ? ORDER BY id"),
                vec![json!(level.as_i32())],
            )
            .await?;
        rows.into_iter()
            .map(|row| {
                WordId::try_from(i64::from(row.id))
                    .map_err(|error| DbError::Decode(error.to_string()))
            })
            .collect()
    }

    pub async fn translation_words_for_hsk(&self, level: HskLevel) -> Result<Vec<Word>, DbError> {
        self.0
            .words(
                &sql::translation_words(level.system()),
                vec![json!(level.as_i32())],
            )
            .await
    }

    pub async fn words_by_ids(&self, ids: &BTreeSet<WordId>) -> Result<Vec<Word>, DbError> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let placeholders = vec!["?"; ids.len()].join(",");
        self.0
            .words(
                &sql::words_by_ids(&placeholders),
                ids.iter().map(|id| json!(id.as_i32())).collect(),
            )
            .await
    }

    pub async fn word_by_id(&self, id: WordId) -> Result<Option<Word>, DbError> {
        Ok(self
            .0
            .words(sql::WORD_BY_ID, vec![json!(id.as_i32())])
            .await?
            .into_iter()
            .next())
    }

    pub async fn suggest_words(&self, input: &str, limit: u32) -> Result<Vec<Word>, DbError> {
        let query = input.trim();
        if query.is_empty() {
            return Ok(Vec::new());
        }
        self.search_words(query, BrowseField::All, limit.clamp(1, 20))
            .await
    }

    pub async fn words_by_simplified(&self, spellings: &[&str]) -> Result<Vec<Word>, DbError> {
        if spellings.is_empty() {
            return Ok(Vec::new());
        }
        let mut words = Vec::new();
        for chunk in spellings.chunks(150) {
            let placeholders = vec!["?"; chunk.len()].join(",");
            let mut found = self
                .0
                .words(
                    &sql::words_by_simplified(&placeholders),
                    chunk.iter().map(|spelling| json!(spelling)).collect(),
                )
                .await?;
            words.append(&mut found);
        }
        Ok(words)
    }

    pub async fn lookup_hanzi(&self, text: &str) -> Result<Vec<Word>, DbError> {
        self.0
            .words(sql::LOOKUP_HANZI, vec![json!(text), json!(text)])
            .await
    }

    pub async fn lookup_pinyin(&self, text: &str) -> Result<Vec<Word>, DbError> {
        self.0
            .words(sql::LOOKUP_PINYIN, vec![json!(text), json!(text)])
            .await
    }

    pub async fn count_words(&self, exclusions: &BTreeSet<WordId>) -> Result<u32, DbError> {
        #[derive(Deserialize)]
        struct Count {
            count: u32,
        }
        let (sql, parameters) = sql::count_words(exclusions);
        let counts: Vec<Count> = self.0.query(&sql, parameters).await?;
        match counts.as_slice() {
            [count] => Ok(count.count),
            _ => Err(DbError::Decode(
                "Expected one dictionary count row".to_owned(),
            )),
        }
    }

    pub async fn word_at_offset(
        &self,
        offset: u32,
        exclusions: &BTreeSet<WordId>,
    ) -> Result<Option<Word>, DbError> {
        let (sql, parameters) = sql::word_at_offset(offset, exclusions);
        Ok(self.0.words(&sql, parameters).await?.into_iter().next())
    }

    pub async fn ambient_vocabulary(&self) -> Result<Vec<String>, DbError> {
        #[derive(Deserialize)]
        struct AmbientRow {
            simplified: String,
        }
        let rows: Vec<AmbientRow> = self.0.query(sql::AMBIENT_VOCABULARY, Vec::new()).await?;
        Ok(rows.into_iter().map(|row| row.simplified).collect())
    }

    pub async fn game_words_for_hsk(&self, system: u8, level: u8) -> Result<Vec<Word>, DbError> {
        let system = match system {
            2 if (1..=6).contains(&level) => HskSystem::Hsk2,
            3 if (1..=7).contains(&level) => HskSystem::Hsk3,
            _ => {
                return Err(DbError::Decode(
                    "Invalid HSK selection for Cloud Match".to_owned(),
                ));
            }
        };
        self.0
            .words(&sql::game_words(system), vec![json!(level)])
            .await
    }
}

pub use search::{BrowsePage, BrowseSearch, DictionaryEntrySummary, LoadedWordSearch};

pub use meanings::DictionaryMeaning;

pub use sentence_enrichment::VerifiedVocabulary;
