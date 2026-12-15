use serde::Deserialize;

use super::projection::{Projection, decode};
use crate::{DefinitionOrigin, Evidence, ReadingEvidence, RemoteEvidence, SourceError};

#[derive(Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SearchKind {
    Char,
    Word,
}

impl SearchKind {
    pub fn for_query(query: &str) -> Self {
        if query.chars().count() == 1 {
            Self::Char
        } else {
            Self::Word
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Char => "char",
            Self::Word => "word",
        }
    }
}

#[derive(Deserialize)]
struct SearchResponse {
    query: String,
    kind: SearchKind,
    characters: Vec<CharacterDto>,
    words: Vec<WordDto>,
}

#[derive(Deserialize)]
struct CharacterDto {
    #[serde(rename = "char")]
    character: String,
    pinyin_readings: Vec<String>,
    #[serde(flatten)]
    metadata: MetadataDto,
}

#[derive(Deserialize)]
struct WordDto {
    word: String,
    #[serde(flatten)]
    metadata: MetadataDto,
}

#[derive(Deserialize)]
struct MetadataDto {
    pinyin: Option<String>,
    bopomofo: Option<String>,
    english: Option<String>,
    pos: Option<String>,
    pos_label: Option<String>,
    taiwan_rank: Option<u64>,
    tocfl_level: Option<u32>,
    tocfl_level_name: Option<String>,
    tocfl_level_slug: Option<String>,
}

impl MetadataDto {
    fn project(
        self,
        word: String,
        readings: Vec<String>,
        evidence: &mut Evidence,
    ) -> Result<bool, SourceError> {
        let mut limits = Projection::default();
        let readings = limits
            .labels(readings)
            .into_iter()
            .map(|pinyin| ReadingEvidence {
                pinyin,
                tags: Vec::new(),
            })
            .collect();
        let entry = RemoteEvidence {
            traditional: Some(word.clone()),
            word,
            pinyin: limits.reading(self.pinyin),
            readings,
            zhuyin: limits.label(self.bopomofo),
            definition: limits.definition(self.english),
            definition_origin: DefinitionOrigin::AiGenerated,
            parts_of_speech: limits.label(self.pos).into_iter().collect(),
            pos_label: limits.label(self.pos_label),
            stable_key: None,
            taiwan_rank: self.taiwan_rank,
            tocfl_level: self.tocfl_level,
            tocfl_level_name: limits.label(self.tocfl_level_name),
            tocfl_level_slug: limits.label(self.tocfl_level_slug),
            curricula: Vec::new(),
        };
        limits.push(evidence, entry)
    }
}

pub fn project(evidence: &mut Evidence, bytes: &[u8]) -> Result<(), SourceError> {
    let response: SearchResponse = decode(bytes)?;
    if response.query != evidence.query || response.kind != SearchKind::for_query(&evidence.query) {
        return Err(SourceError::InvalidData("Taiwan Mandarin query mismatch".into()));
    }
    match response.kind {
        SearchKind::Char => {
            for item in response.characters {
                if item.character != evidence.query {
                    continue;
                }
                if !item.metadata.project(item.character, item.pinyin_readings, evidence)? {
                    break;
                }
            }
        }
        SearchKind::Word => {
            for item in response.words {
                if item.word != evidence.query {
                    continue;
                }
                if !item.metadata.project(item.word, Vec::new(), evidence)? {
                    break;
                }
            }
        }
    }
    Ok(())
}
