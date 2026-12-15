use std::collections::BTreeSet;

use crate::{SelectQuery, SqlFragment, SqlStatement, dictionary::LexicalEntries};
use serde_json::json;
use zipeek_core::{HskSystem, WordId, practice::PracticeFilter};

const PART_OF_SPEECH: &str = r#"
EXISTS (
    SELECT 1
    FROM lexical_senses AS s
    JOIN lexical_sense_pos AS p ON p.sense_id = s.id
    WHERE s.entry_id = lexical_entry_proficiency_projection.id
      AND p.code = ?
)
"#;

#[derive(Clone, Copy)]
pub enum PracticeSelectionPolicy {
    Strict,
    AdjacentLevels,
    AdjacentLevelsAndAnyPartOfSpeech,
}

impl PracticeSelectionPolicy {
    fn level_delta(self) -> i32 {
        match self {
            Self::Strict => 0,
            Self::AdjacentLevels | Self::AdjacentLevelsAndAnyPartOfSpeech => 1,
        }
    }

    fn filters_part_of_speech(self) -> bool {
        !matches!(self, Self::AdjacentLevelsAndAnyPartOfSpeech)
    }
}

pub struct PracticeVocabularyQuery(SelectQuery);

impl PracticeVocabularyQuery {
    pub fn new(
        filter: &PracticeFilter,
        exclusions: &BTreeSet<WordId>,
        policy: PracticeSelectionPolicy,
    ) -> Self {
        let mut query = Self::base();
        let (column, maximum) = match filter.level.system() {
            HskSystem::Hsk2 => (LexicalEntries::HSK2_LEVEL, 6),
            HskSystem::Hsk3 => (LexicalEntries::HSK3_LEVEL, 7),
        };
        let level = filter.level.as_i32();
        let delta = policy.level_delta();
        query.filter(column.between(
            json!((level - delta).max(1)),
            json!((level + delta).min(maximum)),
        ));
        if policy.filters_part_of_speech() && !filter.part_of_speech.is_empty() {
            query.filter(SqlFragment::any(
                filter
                    .part_of_speech
                    .iter()
                    .map(|pos| SqlFragment::new(PART_OF_SPEECH, [json!(pos.as_str())])),
            ));
        }
        Self::exclude(&mut query, exclusions);
        Self(query)
    }

    pub fn hsk_union(exclusions: &BTreeSet<WordId>) -> Self {
        let mut query = Self::base();
        query.filter(SqlFragment::any([
            LexicalEntries::HSK2_LEVEL.is_not_null(),
            LexicalEntries::HSK3_LEVEL.is_not_null(),
        ]));
        Self::exclude(&mut query, exclusions);
        Self(query)
    }

    pub fn select(&self) -> SqlStatement {
        self.0.select("*")
    }

    pub fn page(&self, offset: u32, limit: u32) -> SqlStatement {
        let mut query = self.0.clone();
        query.paginate(limit, offset);
        query.select("*")
    }

    fn base() -> SelectQuery {
        let mut query = SelectQuery::from_table(LexicalEntries::TABLE);
        query.order_by(LexicalEntries::ID.asc());
        query
    }

    fn exclude(query: &mut SelectQuery, exclusions: &BTreeSet<WordId>) {
        if !exclusions.is_empty() {
            query.filter(
                LexicalEntries::ID.not_in_values(exclusions.iter().map(|id| json!(id.as_i32()))),
            );
        }
    }
}
