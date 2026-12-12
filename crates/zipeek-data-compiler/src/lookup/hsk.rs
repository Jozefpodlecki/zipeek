use std::result;
use thiserror::Error;
use zipeek_data_protocol::{
    Hsk2Band, Hsk3Band, HskMembership, IdentityError, SourceRecordId, SourceReference,
    SourceSnapshotId,
};

use super::{SourceIndex, numeric};

#[derive(Debug, Error)]
pub enum HskError {
    #[error("invalid HSK level inventory")]
    Inventory,
    #[error("unsupported HSK level {level}")]
    Level { level: String },
    #[error("conflicting HSK membership in one source record")]
    Membership,
    #[error("conflicting exact HSK evidence for {simplified} {pinyin}, records {records:?}")]
    ConflictingEvidence {
        simplified: String,
        pinyin: String,
        records: Vec<u32>,
    },
    #[error(transparent)]
    Identity(#[from] IdentityError),
}

type Result<T> = result::Result<T, HskError>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HskEvidence {
    pub membership: HskMembership,
    pub frequency_rank: Option<u32>,
    pub sources: Vec<SourceReference>,
}

fn parse_levels(value: &serde_json::Value) -> Result<HskMembership> {
    let levels = value.as_array().ok_or(HskError::Inventory)?;
    let mut membership = HskMembership {
        hsk2: None,
        hsk3: None,
    };
    for level in levels {
        let level = level.as_str().ok_or(HskError::Inventory)?;
        if let Some(band) = level.strip_prefix("old-") {
            let band = band
                .parse::<i32>()
                .ok()
                .and_then(|value| Hsk2Band::try_from(value).ok())
                .ok_or_else(|| HskError::Level {
                    level: level.into(),
                })?;
            if membership.hsk2.is_some_and(|previous| previous != band) {
                return Err(HskError::Membership);
            }
            membership.hsk2 = Some(band);
        } else if let Some(band) = level.strip_prefix("new-") {
            let band = if band == "7+" {
                Some(Hsk3Band::SevenToNine)
            } else {
                band.parse::<i32>()
                    .ok()
                    .and_then(|value| Hsk3Band::try_from(value).ok())
            };
            let band = band.ok_or_else(|| HskError::Level {
                level: level.into(),
            })?;
            if membership.hsk3.is_some_and(|previous| previous != band) {
                return Err(HskError::Membership);
            }
            membership.hsk3 = Some(band);
        } else {
            return Err(HskError::Level {
                level: level.into(),
            });
        }
    }
    Ok(membership)
}

impl SourceIndex {
    pub fn hsk_evidence(
        &self,
        simplified: &str,
        traditional: &str,
        pinyin: &str,
    ) -> Result<Option<HskEvidence>> {
        let reading = numeric(pinyin);
        let mut evidence: Option<HskEvidence> = None;
        for record in self.find(Some(simplified), Some(pinyin), Some(5)) {
            if record.value["simplified"].as_str() != Some(simplified) {
                continue;
            }
            let matching_form = record.value["forms"].as_array().is_some_and(|forms| {
                forms.iter().any(|form| {
                    form["traditional"].as_str() == Some(traditional)
                        && form
                            .pointer("/transcriptions/numeric")
                            .and_then(serde_json::Value::as_str)
                            .is_some_and(|pinyin| numeric(pinyin) == reading)
                })
            });
            if !matching_form {
                continue;
            }
            let membership = parse_levels(&record.value["level"])?;
            let frequency_rank = record.value["frequency"]
                .as_u64()
                .and_then(|rank| u32::try_from(rank).ok())
                .filter(|rank| *rank > 0);
            let source = SourceReference {
                snapshot_id: SourceSnapshotId::new(5)?,
                record_id: SourceRecordId::new(record.record_id)?,
                original_text: None,
            };
            if let Some(previous) = &mut evidence {
                if previous.membership != membership || previous.frequency_rank != frequency_rank {
                    let mut records = previous
                        .sources
                        .iter()
                        .map(|source| source.record_id.get())
                        .collect::<Vec<_>>();
                    records.push(record.record_id);
                    return Err(HskError::ConflictingEvidence {
                        simplified: simplified.into(),
                        pinyin: pinyin.into(),
                        records,
                    });
                }
                previous.sources.push(source);
            } else {
                evidence = Some(HskEvidence {
                    membership,
                    frequency_rank,
                    sources: vec![source],
                });
            }
        }
        Ok(evidence)
    }
}

#[cfg(test)]
mod tests {
    use super::{Hsk2Band, Hsk3Band, parse_levels};
    use serde_json::json;

    #[test]
    fn hsk_bands_remain_independent() {
        let membership = parse_levels(&json!(["old-3", "new-7+"])).unwrap();
        assert_eq!(membership.hsk2, Some(Hsk2Band::Three));
        assert_eq!(membership.hsk3, Some(Hsk3Band::SevenToNine));
        assert!(parse_levels(&json!(["old-2", "old-3"])).is_err());
        assert!(parse_levels(&json!(["easy"])).is_err());
    }
}
