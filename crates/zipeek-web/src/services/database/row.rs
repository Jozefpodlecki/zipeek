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

#[cfg(test)]
mod tests {
    use super::*;
    use zipeek_core::{Hsk3Level, PartOfSpeech};

    fn row() -> WordRow {
        WordRow {
            id: 3001,
            simplified: "学习".into(),
            traditional: Some("學習".into()),
            pinyin: "xué xí".into(),
            pinyin_numeric: Some("xue2 xi2".into()),
            english: Some("to study|to learn".into()),
            part_of_speech: Some("noun,verb".into()),
            hsk2_level: None,
            hsk3_level: Some(7),
            frequency: None,
        }
    }

    #[test]
    fn typed_rows_preserve_source_labels_glosses_and_null_metadata() {
        let word = Word::try_from(row()).unwrap();
        assert_eq!(word.pinyin, "xué xí");
        assert_eq!(word.english.as_deref(), Some("to study|to learn"));
        assert_eq!(word.hsk3_level, Some(Hsk3Level::SevenToNine));
        assert_eq!((word.hsk2_level, word.frequency), (None, None));
        assert_eq!(word.part_of_speech, [PartOfSpeech::Noun, PartOfSpeech::Verb]);
    }

    #[test]
    fn cedict_only_word_without_hsk_membership_is_valid() {
        let word = Word::try_from(WordRow {
            id: 59266,
            simplified: "摇滚乐".into(),
            traditional: Some("搖滾樂".into()),
            pinyin: "yáo gǔn yuè".into(),
            pinyin_numeric: Some("yao2 gun3 yue4".into()),
            hsk3_level: None,
            ..row()
        }).unwrap();
        assert_eq!(word.simplified, "摇滚乐");
        assert_eq!((word.hsk2_level, word.hsk3_level), (None, None));
    }

    #[test]
    fn corrupt_ids_levels_labels_and_pos_are_actionable_errors() {
        for invalid in [
            WordRow { id: 0, ..row() },
            WordRow { hsk3_level: Some(9), ..row() },
            WordRow { pinyin: " ".into(), hsk3_level: None, ..row() },
            WordRow { simplified: " ".into(), hsk3_level: None, ..row() },
            WordRow { part_of_speech: Some("noun,unknown".into()), ..row() },
        ] {
            assert!(matches!(Word::try_from(invalid), Err(DbError::InvalidRow { .. })));
        }
    }
}
