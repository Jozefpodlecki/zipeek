use zipeek_core::PartOfSpeechError;

use serde::Deserialize;
use zipeek_core::HskLevelError;
use zipeek_core::{Word, WordId};

use super::DbError;

#[derive(Deserialize)]
pub(super) struct WordRow {
    id: i32,
    simplified: String,
    traditional: Option<String>,
    pinyin: String,
    pinyin_numeric: Option<String>,
    english: Option<String>,
    part_of_speech: Option<String>,
    hsk2_level: Option<i32>,
    hsk3_level: Option<i32>,
    frequency: Option<i32>,
}

impl TryFrom<WordRow> for Word {
    type Error = DbError;

    fn try_from(row: WordRow) -> Result<Self, DbError> {
        let invalid = |message: String| DbError::InvalidRow {
            id: row.id,
            message,
        };
        let id = WordId::try_from(i64::from(row.id)).map_err(|error| invalid(error.to_string()))?;
        let hsk2_level = row
            .hsk2_level
            .map(TryInto::try_into)
            .transpose()
            .map_err(|error: HskLevelError| invalid(error.to_string()))?;
        let hsk3_level = row
            .hsk3_level
            .map(TryInto::try_into)
            .transpose()
            .map_err(|error: HskLevelError| invalid(error.to_string()))?;
        if row.simplified.trim().is_empty() || row.pinyin.trim().is_empty() {
            return Err(invalid("blank headword or pinyin".to_owned()));
        }
        let part_of_speech = row
            .part_of_speech
            .as_deref()
            .unwrap_or("")
            .split(',')
            .filter(|token| !token.is_empty())
            .map(str::parse)
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error: PartOfSpeechError| invalid(error.to_string()))?;
        Ok(Word {
            id,
            simplified: row.simplified,
            traditional: row.traditional,
            pinyin: row.pinyin,
            pinyin_numeric: row.pinyin_numeric,
            english: row.english,
            part_of_speech,
            hsk2_level,
            hsk3_level,
            frequency: row.frequency,
        })
    }
}

