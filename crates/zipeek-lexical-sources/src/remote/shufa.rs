use serde::Deserialize;

use super::projection::{Projection, decode};
use crate::{CurriculumEvidence, DefinitionOrigin, Evidence, RemoteEvidence, SourceError};

#[derive(Deserialize)]
struct DictionaryResponse {
    query: String,
    results: Vec<WordDto>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct WordDto {
    simplified: String,
    traditional_forms: Vec<String>,
    senses: Vec<SenseDto>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SenseDto {
    stable_key: String,
    traditional: String,
    pinyin: Option<String>,
    zhuyin: Option<String>,
    definition: Option<String>,
    parts_of_speech: Vec<String>,
    curricula: Vec<CurriculumEvidence>,
}

impl SenseDto {
    fn project(self, word: &str, evidence: &mut Evidence) -> Result<bool, SourceError> {
        let mut limits = Projection::default();
        let entry = RemoteEvidence {
            word: word.to_owned(),
            traditional: Some(self.traditional),
            pinyin: limits.reading(self.pinyin),
            readings: Vec::new(),
            zhuyin: limits.label(self.zhuyin),
            definition: limits.definition(self.definition),
            definition_origin: DefinitionOrigin::CcCedictDerived,
            parts_of_speech: limits.labels(self.parts_of_speech),
            pos_label: None,
            stable_key: limits.stable_key(self.stable_key),
            taiwan_rank: None,
            tocfl_level: None,
            tocfl_level_name: None,
            tocfl_level_slug: None,
            curricula: limits.curricula(self.curricula),
        };
        limits.push(evidence, entry)
    }
}

pub fn project(evidence: &mut Evidence, bytes: &[u8]) -> Result<(), SourceError> {
    let response: DictionaryResponse = decode(bytes)?;
    if response.query != evidence.query {
        return Err(SourceError::InvalidData("Shufa query mismatch".into()));
    }
    'words: for word in response.results {
        if word.simplified != evidence.query && !word.traditional_forms.contains(&evidence.query) {
            continue;
        }
        if word.simplified.is_empty() || word.simplified.chars().count() > 128 {
            return Err(SourceError::InvalidData("Shufa headword outside supported bounds".into()));
        }
        for sense in word.senses {
            if !word.traditional_forms.contains(&sense.traditional)
                || (word.simplified != evidence.query && sense.traditional != evidence.query)
            {
                continue;
            }
            if sense.traditional.is_empty() || sense.traditional.chars().count() > 128 {
                return Err(SourceError::InvalidData("Shufa traditional form outside supported bounds".into()));
            }
            if !sense.project(&word.simplified, evidence)? {
                break 'words;
            }
        }
    }
    Ok(())
}
