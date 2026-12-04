use serde::Deserialize;
use serde_json::json;
use std::collections::BTreeMap;
use zipeek_core::WordId;

use zipeek_db::dictionary::SENSE_TEXT;

use crate::platform::database::queries::DbError;

use super::DictionaryRepository;

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct DictionaryMeaning {
    pub sense_order: i32,
    pub definition: String,
    pub categories: Vec<String>,
    pub qualifiers: Vec<MeaningQualifier>,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct MeaningQualifier {
    pub kind: String,
    pub code: String,
    pub annotation: String,
}

impl MeaningQualifier {
    pub fn label(&self) -> &str {
        match (self.kind.as_str(), self.code.as_str()) {
            ("region", "taiwan" | "TW") => "Taiwan",
            ("region", "CN") => "Mainland China",
            ("usage", "loanword") => "Loanword",
            ("usage", "figurative") => "Figurative",
            ("register" | "usage", "colloquial") => "Colloquial",
            ("register" | "usage", "archaic") => "Archaic",
            ("register" | "usage", "literary") => "Literary",
            ("register" | "usage", "slang") => "Slang",
            _ => &self.code,
        }
    }
}

#[derive(Deserialize)]
struct MeaningRow {
    sense_order: i32,
    definition: String,
}

#[derive(Deserialize)]
struct MetadataRow {
    sense_order: i32,
    kind: String,
    code: String,
    label: String,
}

pub fn assemble_meanings(
    rows: Vec<(i32, String)>,
    metadata: Vec<(i32, String, String, String)>,
) -> Vec<DictionaryMeaning> {
    let mut senses = BTreeMap::<i32, DictionaryMeaning>::new();
    for (sense_order, definition) in rows {
        if sense_order <= 0 || definition.trim().is_empty() {
            continue;
        }
        senses.entry(sense_order).or_insert(DictionaryMeaning {
            sense_order,
            definition,
            categories: Vec::new(),
            qualifiers: Vec::new(),
        });
    }
    for (sense_order, kind, code, label) in metadata {
        let Some(sense) = senses.get_mut(&sense_order) else {
            continue;
        };
        if kind == "category" {
            if !sense.categories.contains(&label) {
                sense.categories.push(label);
            }
        } else if !sense
            .qualifiers
            .iter()
            .any(|existing| existing.kind == kind && existing.code == code)
        {
            sense.qualifiers.push(MeaningQualifier {
                kind,
                code,
                annotation: label,
            });
        }
    }
    senses.into_values().collect()
}

impl DictionaryRepository<'_> {
    pub async fn word_meanings(&self, word_id: WordId) -> Result<Vec<DictionaryMeaning>, DbError> {
        let params = vec![json!(word_id.as_i32())];
        let rows: Vec<MeaningRow> = self.0.query(
            &format!("SELECT sense_order, definition FROM ({SENSE_TEXT}) d WHERE entry_id = ? AND definition IS NOT NULL ORDER BY sense_order"),
            params.clone(),
        ).await?;
        let metadata: Vec<MetadataRow> = self.0.query(
            r#"SELECT s.sense_order, 'category' AS kind, c.slug AS code, c.label AS label
FROM lexical_senses s JOIN lexical_sense_categories sc ON sc.sense_id = s.id JOIN categories c ON c.id = sc.category_id WHERE s.entry_id = ?
UNION ALL
SELECT s.sense_order, 'usage', q.code, q.code FROM lexical_senses s JOIN lexical_sense_qualifiers q ON q.sense_id=s.id WHERE s.entry_id = ?
UNION ALL
SELECT s.sense_order, 'region', r.region, r.region FROM lexical_senses s JOIN lexical_sense_regions r ON r.sense_id=s.id WHERE s.entry_id = ?
ORDER BY sense_order, kind, code"#,
            vec![json!(word_id.as_i32()), json!(word_id.as_i32()), json!(word_id.as_i32())],
        ).await?;
        Ok(assemble_meanings(
            rows.into_iter()
                .map(|r| (r.sense_order, r.definition))
                .collect(),
            metadata
                .into_iter()
                .map(|r| (r.sense_order, r.kind, r.code, r.label))
                .collect(),
        ))
    }
}
