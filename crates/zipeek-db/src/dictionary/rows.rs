use serde::Deserialize;

/// Projection of a lexical entry with aggregated meanings and parts of speech.
/// The unsigned fields retain the physical DuckDB types until domain conversion.
#[derive(Debug, Deserialize)]
pub struct WordProjectionRow {
    pub id: u32,
    pub simplified: String,
    pub traditional: String,
    pub pinyin: String,
    pub pinyin_numeric: String,
    pub kind: String,
    pub english: Option<String>,
    pub part_of_speech: Option<String>,
    pub hsk2_level: Option<u8>,
    pub hsk3_level: Option<u8>,
    pub frequency: Option<u32>,
}
