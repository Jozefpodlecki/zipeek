use serde::Deserialize;
use std::num::TryFromIntError;
use zipeek_core::{HskLevelError, PartOfSpeechError, Word, WordId, WordIdError};
use zipeek_db::dictionary::WordProjectionRow;

use super::DbError;

#[derive(Deserialize)]
#[serde(transparent)]
pub struct WordRow(WordProjectionRow);

#[derive(Debug, thiserror::Error)]
pub enum WordRowError {
    #[error(transparent)]
    Id(#[from] WordIdError),
    #[error(transparent)]
    Hsk(#[from] HskLevelError),
    #[error(transparent)]
    PartOfSpeech(#[from] PartOfSpeechError),
    #[error("Frequency rank exceeds the supported range: {0}")]
    Frequency(#[from] TryFromIntError),
    #[error("Blank simplified headword")]
    BlankHeadword,
    #[error("Blank pinyin for headword {headword:?} (entry kind {kind:?})")]
    BlankPinyin { headword: String, kind: String },
}

impl TryFrom<WordRow> for Word {
    type Error = DbError;

    fn try_from(row: WordRow) -> Result<Self, DbError> {
        let row = row.0;
        let invalid = |source: WordRowError| DbError::InvalidRow { id: row.id, source };
        let id = WordId::try_from(i64::from(row.id)).map_err(|error| invalid(error.into()))?;
        let hsk2_level = row
            .hsk2_level
            .map(|level| i32::from(level).try_into())
            .transpose()
            .map_err(|error: HskLevelError| invalid(error.into()))?;
        let hsk3_level = row
            .hsk3_level
            .map(|level| i32::from(level).try_into())
            .transpose()
            .map_err(|error: HskLevelError| invalid(error.into()))?;
        let frequency = row
            .frequency
            .map(i32::try_from)
            .transpose()
            .map_err(|error| invalid(error.into()))?;
        if row.simplified.trim().is_empty() {
            return Err(invalid(WordRowError::BlankHeadword));
        }
        if row.pinyin.trim().is_empty() && row.kind != "symbol" {
            return Err(invalid(WordRowError::BlankPinyin {
                headword: row.simplified,
                kind: row.kind,
            }));
        }
        let part_of_speech = row
            .part_of_speech
            .as_deref()
            .unwrap_or("")
            .split(',')
            .filter(|token| !token.is_empty())
            .map(str::parse)
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error: PartOfSpeechError| invalid(error.into()))?;
        Ok(Word {
            id,
            simplified: row.simplified,
            traditional: Some(row.traditional),
            pinyin: row.pinyin,
            pinyin_numeric: Some(row.pinyin_numeric),
            english: row.english,
            part_of_speech,
            hsk2_level,
            hsk3_level,
            frequency,
        })
    }
}
