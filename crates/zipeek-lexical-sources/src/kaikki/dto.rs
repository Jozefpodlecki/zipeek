use crate::validated_query;
use serde::Deserialize;
use std::collections::BTreeSet;

#[derive(Deserialize)]
pub struct RecordDto {
    pub word: String,
    pub lang_code: String,
    pub pos: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub sounds: Vec<SoundDto>,
    #[serde(default)]
    pub senses: Vec<SenseDto>,
}

#[derive(Deserialize)]
pub struct SoundDto {
    pub zh_pron: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
}

#[derive(Deserialize)]
pub struct SenseDto {
    pub id: Option<String>,
    #[serde(default)]
    pub glosses: Vec<String>,
    #[serde(default)]
    pub raw_glosses: Vec<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub topics: Vec<String>,
    #[serde(default)]
    pub synonyms: Vec<RelationDto>,
    #[serde(default)]
    pub antonyms: Vec<RelationDto>,
    #[serde(default)]
    pub examples: Vec<ExampleDto>,
}

#[derive(Deserialize)]
pub struct RelationDto {
    pub word: Option<String>,
    pub roman: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
}

#[derive(Deserialize)]
pub struct ExampleDto {
    pub text: Option<String>,
    pub english: Option<String>,
    pub roman: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
}

#[derive(Deserialize)]
pub struct IndexRecord {
    pub word: String,
    lang_code: String,
    #[serde(default)]
    forms: Vec<IndexForm>,
}

#[derive(Deserialize)]
struct IndexForm {
    form: String,
    #[serde(default)]
    tags: Vec<String>,
}

impl IndexRecord {
    pub fn eligible(&self) -> bool {
        matches!(self.lang_code.as_str(), "zh" | "cmn")
    }

    pub fn keys(&self) -> BTreeSet<&str> {
        let mut keys = BTreeSet::new();
        if validated_query(&self.word).is_ok_and(|query| query == self.word.as_str()) {
            keys.insert(self.word.as_str());
        }
        for form in &self.forms {
            let script = form
                .tags
                .iter()
                .any(|tag| matches!(tag.as_str(), "Traditional-Chinese" | "Simplified-Chinese"));
            let only_orthographic = form.tags.iter().all(|tag| {
                matches!(
                    tag.as_str(),
                    "Traditional-Chinese" | "Simplified-Chinese" | "alternative"
                )
            });
            if script
                && only_orthographic
                && validated_query(&form.form).is_ok_and(|query| query == form.form.as_str())
            {
                keys.insert(form.form.as_str());
            }
        }
        keys
    }
}
