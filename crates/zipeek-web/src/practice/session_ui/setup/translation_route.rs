use crate::practice::filter_source::encode;

use zipeek_exercises::practice_draft::{TranslationDirection, VocabularySource};

pub(super) fn source(vocabulary: &VocabularySource) -> String {
    match vocabulary {
        VocabularySource::PersonalSet { reference } => format!("saved:{reference}"),
        VocabularySource::Dictionary(filters) => {
            encode(filters)
        }
    }
}

pub(super) const fn direction(direction: TranslationDirection) -> &'static str {
    match direction {
        TranslationDirection::ChineseToEnglish => "zh-to-en",
        TranslationDirection::EnglishToChinese => "en-to-zh",
        TranslationDirection::Mixed => "mixed",
    }
}

