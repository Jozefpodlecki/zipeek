use serde::Deserialize;
use serde_json::json;
use zipeek_core::{LexicalEntryId, LexicalReference, SenseId, material::*};
use crate::SqlStatement;

pub fn lexical_reference_check(references: &[&DictionaryLexicalReference]) -> SqlStatement {
    if references.is_empty() { return SqlStatement { sql: "SELECT true AS valid".into(), parameters: Vec::new() }; }
    let rows = vec!["(?, CAST(? AS UINTEGER), CAST(? AS UINTEGER))"; references.len()].join(", ");
    SqlStatement {
        sql: format!("SELECT count(*) = {} AS valid FROM (VALUES {rows}) AS requested(dictionary_sha256, entry_id, sense_id) JOIN lexical_metadata d ON d.dictionary_sha256 = requested.dictionary_sha256 JOIN lexical_entries e ON e.id = requested.entry_id LEFT JOIN lexical_senses s ON s.id = requested.sense_id AND s.entry_id = e.id WHERE requested.sense_id IS NULL OR s.id IS NOT NULL", references.len()),
        parameters: references.iter().flat_map(|item| [json!(item.dictionary_sha256), json!(item.target.entry_id), json!(item.target.sense_id)]).collect(),
    }
}

pub fn occurrence_references(analysis: &SentenceAnalysis) -> SqlStatement {
    if analysis.vocabulary.is_empty() { return SqlStatement { sql: "SELECT NULL::UINTEGER AS position, NULL::UINTEGER AS entry_id, NULL::UINTEGER AS sense_id, NULL::VARCHAR AS dictionary_sha256 WHERE false".into(), parameters: Vec::new() }; }
    let rows = vec!["(CAST(? AS UINTEGER), ?)"; analysis.vocabulary.len()].join(", ");
    SqlStatement {
        sql: format!(r#"SELECT requested.position, min(e.id)::UINTEGER AS entry_id,
    CASE WHEN count(DISTINCT s.id) = 1 THEN min(s.id)::UINTEGER ELSE NULL END AS sense_id,
    d.dictionary_sha256
FROM (VALUES {rows}) AS requested(position, surface_text)
JOIN word_search_keys k ON k.simplified = requested.surface_text OR k.traditional = requested.surface_text
JOIN lexical_entries e ON e.id = k.word_id
LEFT JOIN lexical_senses s ON s.entry_id = e.id
CROSS JOIN lexical_metadata d
GROUP BY requested.position, d.dictionary_sha256
HAVING count(DISTINCT e.id) = 1
ORDER BY requested.position"#),
        parameters: analysis.vocabulary.iter().enumerate().flat_map(|(position, item)| [json!(position), json!(item.surface_text)]).collect(),
    }
}

#[derive(Deserialize)]
pub struct ResolvedOccurrenceReference {
    pub position: usize,
    pub entry_id: LexicalEntryId,
    pub sense_id: Option<SenseId>,
    pub dictionary_sha256: String,
}

impl ResolvedOccurrenceReference {
    pub fn apply(self, analysis: &mut SentenceAnalysis) -> Result<(), &'static str> {
        let observation = analysis.vocabulary.get_mut(self.position).ok_or("Unexpected lexical occurrence")?;
        let resolved = DictionaryLexicalReference { target: LexicalReference { entry_id: self.entry_id, sense_id: self.sense_id }, dictionary_sha256: self.dictionary_sha256 };
        if observation.lexical_reference.as_ref().is_some_and(|existing| existing != &resolved) { return Err("Existing canonical reference conflicts with dictionary resolution"); }
        observation.lexical_reference = Some(resolved);
        Ok(())
    }
}
