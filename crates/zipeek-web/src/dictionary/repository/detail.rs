use serde::Deserialize;
use serde_json::json;
use zipeek_core::WordId;

use crate::platform::database::queries::DbError;

use super::detail_sql::{GRAMMAR_LINKS, RELATIONS};
use super::{DictionaryRepository, RelationType};

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct DictionaryEntryHeader {
    pub simplified: String,
    pub traditional: String,
    pub pinyin: String,
    pub pinyin_numeric: String,
    pub kind: String,
    pub expression_subtype: Option<String>,
    pub literal_gloss: Option<String>,
    pub origin: Option<String>,
    pub story: Option<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct DictionarySense {
    pub sense_order: i32,
    pub definition: Option<String>,
    pub definition_zh: Option<String>,
    pub usage_note: Option<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct DictionarySenseItem {
    pub sense_order: i32,
    pub kind: SenseItemKind,
    pub label: String,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SenseItemKind {
    Gloss,
    PartOfSpeech,
    Category,
    Qualifier,
    Region,
    Classifier,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct DictionaryExample {
    pub sense_order: i32,
    pub chinese: String,
    pub english: Option<String>,
    pub pinyin: Option<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct DictionaryForm {
    pub kind: String,
    pub simplified: String,
    pub traditional: String,
    pub pinyin: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct DictionaryGrammarLink {
    pub sense_order: i32,
    pub pattern_id: u16,
    pub label: String,
    pub region: usize,
    pub role: String,
    pub note: Option<String>,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RelationDirection {
    Outgoing,
    Incoming,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct DictionaryRelation {
    pub sense_order: Option<i32>,
    pub sense_id: Option<u32>,
    pub direction: RelationDirection,
    pub relation_type: RelationType,
    pub target_entry_id: i32,
    pub target_sense_id: Option<u32>,
    pub target_sense_order: Option<i32>,
    pub target_simplified: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DictionaryEntryDetail {
    pub header: DictionaryEntryHeader,
    pub senses: Vec<DictionarySense>,
    pub items: Vec<DictionarySenseItem>,
    pub examples: Vec<DictionaryExample>,
    pub forms: Vec<DictionaryForm>,
    pub grammar: Vec<DictionaryGrammarLink>,
    pub relations: Vec<DictionaryRelation>,
}

impl DictionaryRepository<'_> {
    pub async fn entry_detail(&self, id: WordId) -> Result<Option<DictionaryEntryDetail>, DbError> {
        let params = vec![json!(id.as_i32())];
        let headers: Vec<DictionaryEntryHeader> = self.0.query(
            "SELECT simplified, traditional, pinyin, pinyin_numeric, kind, expression_subtype, literal_gloss, origin, story FROM lexical_entries WHERE id = ?",
            params.clone(),
        ).await?;
        let header = match headers.as_slice() {
            [] => return Ok(None),
            [header] => header.clone(),
            _ => {
                return Err(DbError::Decode(
                    "Duplicate dictionary entry identity".to_owned(),
                ));
            }
        };
        let senses = self.0.query(
            "SELECT sense_order, definition, definition_zh, usage_note FROM lexical_senses WHERE entry_id = ? ORDER BY sense_order",
            params.clone(),
        ).await?;
        let items = self.0.query(SENSE_ITEMS, params.clone()).await?;
        let examples = self
            .0
            .query(
                r#"SELECT s.sense_order, e.chinese, e.english, e.pinyin
FROM lexical_senses AS s
JOIN lexical_examples AS e ON e.sense_id = s.id
WHERE s.entry_id = ?
ORDER BY s.sense_order, e.example_order"#,
                params.clone(),
            )
            .await?;
        let forms = self.0.query(
            "SELECT kind, simplified, traditional, pinyin FROM lexical_forms WHERE entry_id = ? ORDER BY form_order",
            params.clone(),
        ).await?;
        let grammar = self.0.query(GRAMMAR_LINKS, params.clone()).await?;
        let relations = self
            .0
            .query(RELATIONS, vec![json!(id.as_i32()), json!(id.as_i32())])
            .await?;
        Ok(Some(DictionaryEntryDetail {
            header,
            senses,
            items,
            examples,
            forms,
            grammar,
            relations,
        }))
    }
}

const SENSE_ITEMS: &str = r#"
WITH senses AS (
    SELECT id, sense_order FROM lexical_senses WHERE entry_id = ?
), items AS (
    SELECT s.sense_order, 'gloss' AS kind, g.gloss AS label, g.gloss_order AS item_order
    FROM senses AS s JOIN lexical_glosses AS g ON g.sense_id = s.id
    UNION ALL
    SELECT s.sense_order, 'part_of_speech', p.label, 0
    FROM senses AS s JOIN lexical_sense_pos AS m ON m.sense_id = s.id
    JOIN parts_of_speech AS p ON p.code = m.code
    UNION ALL
    SELECT s.sense_order, 'category', c.label, 0
    FROM senses AS s JOIN lexical_sense_categories AS m ON m.sense_id = s.id
    JOIN categories AS c ON c.id = m.category_id
    UNION ALL
    SELECT s.sense_order, 'qualifier', q.code, 0
    FROM senses AS s JOIN lexical_sense_qualifiers AS q ON q.sense_id = s.id
    UNION ALL
    SELECT s.sense_order, 'region', r.region, 0
    FROM senses AS s JOIN lexical_sense_regions AS r ON r.sense_id = s.id
    UNION ALL
    SELECT s.sense_order, 'classifier', e.simplified, m.relation_order
    FROM senses AS s JOIN lexical_classifiers AS m ON m.sense_id = s.id
    JOIN lexical_entries AS e ON e.id = m.target_entry_id
)
SELECT sense_order, kind, label FROM items
ORDER BY sense_order, kind, item_order, label
"#;
