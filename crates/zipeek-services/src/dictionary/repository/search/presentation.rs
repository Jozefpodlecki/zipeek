use super::DictionaryEntrySummary;
use zipeek_application::dictionary::*;
use zipeek_core::Hsk3Level;

impl DictionaryEntrySummary {
    pub fn presentation_descriptor(&self) -> LexicalEntryDescriptor {
        let word = &self.word;
        let alternative_form = word
            .traditional
            .as_ref()
            .filter(|text| !text.trim().is_empty() && *text != &word.simplified)
            .map(|text| WrittenFormDescriptor::new(text.clone(), "zh-Hant"));
        let meaning = word
            .english
            .as_deref()
            .and_then(|summary| {
                summary
                    .split('|')
                    .map(str::trim)
                    .find(|text| !text.is_empty())
            })
            .map(str::to_owned);
        let expression_subtype = self
            .expression_subtype
            .as_deref()
            .filter(|value| !value.trim().is_empty())
            .map(|value| match value {
                "chengyu" => "成语",
                "yanyu" => "谚语",
                "xiehouyu" => "歇后语",
                "guanyongyu" => "惯用语",
                "suyu" => "俗语",
                other => other,
            })
            .map(str::to_owned);
        let mut proficiency = Vec::new();
        if let Some(level) = word.hsk2_level {
            proficiency.push(ProficiencyDescriptor {
                framework: "HSK 2.0".to_owned(),
                level: level.as_i32().to_string(),
            });
        }
        if let Some(level) = word.hsk3_level {
            proficiency.push(ProficiencyDescriptor {
                framework: "HSK 3.0".to_owned(),
                level: if level == Hsk3Level::SevenToNine {
                    "7-9".to_owned()
                } else {
                    level.as_i32().to_string()
                },
            });
        }
        LexicalEntryDescriptor {
            primary_form: WrittenFormDescriptor::new(word.simplified.clone(), "zh-Hans"),
            alternative_form,
            pronunciation: (!word.pinyin.trim().is_empty()).then(|| word.pinyin.clone()),
            meaning,
            entry_type: (!self.kind.trim().is_empty()).then(|| self.kind.replace('_', " ")),
            expression_subtype,
            parts_of_speech: word
                .part_of_speech
                .iter()
                .map(ToString::to_string)
                .collect(),
            proficiency,
        }
    }
}
