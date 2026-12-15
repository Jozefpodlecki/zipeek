use serde::de::DeserializeOwned;

use crate::{CurriculumEvidence, Evidence, EvidenceEntry, RemoteEvidence, SourceError};

const MAX_TEXT_CHARS: usize = 512;
const MAX_LABEL_CHARS: usize = 128;
const MAX_LIST: usize = 8;
const MAX_RECORD_BYTES: usize = 12 * 1024;

pub fn decode<T: DeserializeOwned>(bytes: &[u8]) -> Result<T, SourceError> {
    serde_json::from_slice(bytes).map_err(|error| {
        SourceError::InvalidData(format!(
            "Remote response schema mismatch ({:?}, line {}, column {})",
            error.classify(),
            error.line(),
            error.column()
        ))
    })
}

#[derive(Default)]
pub struct Projection {
    truncated: bool,
}

impl Projection {
    pub fn text(&mut self, value: String, limit: usize) -> String {
        let mut chars = value.chars();
        let text = chars.by_ref().take(limit).collect();
        self.truncated |= chars.next().is_some();
        text
    }

    pub fn definition(&mut self, value: Option<String>) -> Option<String> {
        value
            .filter(|value| !value.trim().is_empty())
            .map(|value| self.text(value, MAX_TEXT_CHARS))
    }

    pub fn label(&mut self, value: Option<String>) -> Option<String> {
        value
            .filter(|value| !value.trim().is_empty())
            .map(|value| self.text(value, MAX_LABEL_CHARS))
    }

    pub fn reading(&mut self, value: Option<String>) -> Option<String> {
        self.label(value.map(|value| value.split_whitespace().collect::<Vec<_>>().join(" ")))
    }

    pub fn labels(&mut self, values: Vec<String>) -> Vec<String> {
        self.truncated |= values.len() > MAX_LIST;
        values
            .into_iter()
            .take(MAX_LIST)
            .filter_map(|value| self.label(Some(value)))
            .collect()
    }

    pub fn stable_key(&mut self, value: String) -> Option<String> {
        if value.is_empty() || value.chars().count() > MAX_TEXT_CHARS {
            self.truncated = true;
            return None;
        }
        Some(value)
    }

    pub fn curricula(&mut self, values: Vec<CurriculumEvidence>) -> Vec<CurriculumEvidence> {
        self.truncated |= values.len() > MAX_LIST;
        values
            .into_iter()
            .take(MAX_LIST)
            .map(|mut value| {
                value.code = self.text(value.code, MAX_LABEL_CHARS);
                value.name = self.text(value.name, MAX_LABEL_CHARS);
                self.truncated |= value.levels.len() > MAX_LIST;
                value.levels.truncate(MAX_LIST);
                value
            })
            .collect()
    }

    pub fn push(
        mut self,
        evidence: &mut Evidence,
        mut entry: RemoteEvidence,
    ) -> Result<bool, SourceError> {
        if serde_json::to_vec(&entry)?.len() > MAX_RECORD_BYTES {
            self.truncated = true;
            entry.curricula.clear();
            entry.readings.clear();
            entry.parts_of_speech.truncate(1);
        }
        evidence.truncated |= self.truncated;
        evidence.push(EvidenceEntry::Remote(entry))
    }
}
