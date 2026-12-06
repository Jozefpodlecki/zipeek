use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use zipeek_db::sentence_bank::SentenceRecord;

const MAX_SENTENCES: usize = 1_000;
const MAX_SNAPSHOT_BYTES: usize = 1024 * 1024;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SentenceSnapshot {
    records: Vec<SentenceRecord>,
}

impl SentenceSnapshot {
    pub fn new(records: Vec<SentenceRecord>) -> Result<Self, String> {
        let snapshot = Self { records };
        snapshot.validate()?;
        Ok(snapshot)
    }

    pub fn records(&self) -> &[SentenceRecord] {
        &self.records
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.records.is_empty() {
            return Err("The selected sentence source is empty".to_owned());
        }
        if self.records.len() > MAX_SENTENCES {
            return Err("Choose a Sentence Set with at most 1,000 sentences".to_owned());
        }
        let mut ids = BTreeSet::new();
        for record in &self.records {
            if !ids.insert(record.id.as_str()) {
                return Err("Sentence source contains duplicate identities".to_owned());
            }
            record.material().map_err(|error| error.to_string())?;
        }
        let size = serde_json::to_vec(self)
            .map_err(|error| error.to_string())?
            .len();
        if size > MAX_SNAPSHOT_BYTES {
            return Err(
                "The sentence source is too large for a resumable session; choose a smaller set"
                    .to_owned(),
            );
        }
        Ok(())
    }
}
