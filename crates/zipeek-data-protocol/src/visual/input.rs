use prost::Message;
use serde::Serialize;

use crate::{LexicalEntry, ReviewStatus, SenseId, wire};

use super::{VISUAL_INPUT_CONTRACT, VisualError, VisualMethodology};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct VisualInput {
    entry: LexicalEntry,
    methodology_sha256: String,
}

impl VisualInput {
    pub fn from_entry(
        entry: &LexicalEntry,
        sense_id: SenseId,
        methodology: &VisualMethodology,
        normalize_pronunciation: impl Fn(&str) -> String,
    ) -> Result<Self, VisualError> {
        let mut sense = entry.senses.iter().find(|sense| sense.id == sense_id).cloned().ok_or(
            VisualError::Target { entry_id: entry.id.get(), sense_id: sense_id.get() }
        )?;
        sense.sources.clear();
        sense.parts_of_speech.sort_unstable_by_key(|value| *value as i32);
        sense.category_ids.sort_unstable();
        sense.qualifiers.sort_unstable_by_key(|value| *value as i32);
        sense.regions.sort_unstable();
        sense.classifiers.sort_unstable_by_key(|reference| (reference.entry_id, reference.sense_id));
        sense.grammar.sort_unstable_by(|left, right| {
            (left.pattern_id, left.role as i32, &left.note).cmp(&(right.pattern_id, right.role as i32, &right.note))
        });
        sense.relations.sort_unstable_by_key(|relation| (relation.kind as i32, relation.target.entry_id, relation.target.sense_id));
        let mut entry = entry.clone();
        entry.pinyin = normalize_pronunciation(&entry.pinyin);
        entry.senses = vec![sense];
        entry.sources.clear();
        entry.hsk = None;
        entry.frequency_rank = None;
        entry.review_status = ReviewStatus::Pending;
        entry.relations.sort_unstable_by_key(|relation| (relation.kind as i32, relation.target.entry_id, relation.target.sense_id));
        entry.forms.retain(|form| form.sense_ids.is_empty() || form.sense_ids.contains(&sense_id));
        for form in &mut entry.forms {
            form.pinyin = normalize_pronunciation(&form.pinyin);
            form.sources.clear();
            form.hsk = None;
            form.sense_ids.retain(|id| *id == sense_id);
        }
        entry.forms.sort_unstable_by(|left, right| {
            (left.kind as i32, &left.simplified, &left.traditional, &left.pinyin, &left.sense_ids)
                .cmp(&(right.kind as i32, &right.simplified, &right.traditional, &right.pinyin, &right.sense_ids))
        });
        Ok(Self { entry, methodology_sha256: methodology.definition_sha256.clone() })
    }

    pub fn family_search_text(&self) -> String {
        let mut words = Vec::new();
        for sense in &self.entry.senses {
            words.extend(sense.glosses.iter().map(String::as_str));
            words.extend(sense.definition.as_deref());
            words.extend(sense.definition_zh.as_deref());
            words.extend(sense.usage_note.as_deref());
        }
        words.join(" ")
    }

    pub fn fingerprint_bytes(&self) -> Vec<u8> {
        let mut bytes = format!("{VISUAL_INPUT_CONTRACT}\n{}\n", self.methodology_sha256).into_bytes();
        bytes.extend(wire::LexicalEntry::from(self.entry.clone()).encode_to_vec());
        bytes
    }
}
