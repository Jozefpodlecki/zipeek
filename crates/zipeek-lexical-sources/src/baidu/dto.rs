use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::slice;

use crate::{SourceError, hex};

#[derive(Serialize, Deserialize)]
#[serde(transparent)]
pub struct RawResponse(Value);

impl RawResponse {
    pub fn parse(bytes: &[u8]) -> Result<Self, SourceError> {
        Ok(serde_json::from_slice(bytes)?)
    }

    pub fn decode(&self) -> Result<BaiduResponse, SourceError> {
        let object = self.0.as_object().ok_or_else(|| SourceError::InvalidData("Baidu returned JSON that is not an object".into()))?;
        if !object.contains_key("errno") {
            return Err(SourceError::InvalidData(format!(
                "Baidu response lacks required errno field (data={}, error={}, code={}, message={}, fields={}); provider response contract not recognized",
                object.contains_key("data"), object.contains_key("error"), object.contains_key("code"), object.contains_key("message"), object.len()
            )));
        }
        BaiduResponse::deserialize(&self.0).map_err(|error| SourceError::InvalidData(format!("Baidu response schema mismatch ({:?}, line {}, column {})", error.classify(), error.line(), error.column())))
    }

    pub fn fingerprint(&self) -> Result<String, SourceError> {
        Ok(hex(&Sha256::digest(serde_json::to_vec(&self.0)?)))
    }
}

#[derive(Deserialize)]
pub struct BaiduResponse {
    pub errno: i64,
    pub data: Option<TermDto>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TermDto {
    pub name: String,
    pub comprehensive_definition: Vec<PronunciationDto>,
    #[serde(default, deserialize_with = "optional_list")]
    pub modifier: Vec<NamedItemDto>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PronunciationDto {
    pub pinyin: Option<String>,
    #[serde(default, deserialize_with = "optional_list")]
    pub basic_definition: Vec<BasicDefinitionDto>,
    #[serde(default, deserialize_with = "optional_list")]
    pub detail_definition: Vec<DetailDefinitionDto>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BasicDefinitionDto {
    pub definition: Option<String>,
    #[serde(default)]
    pub cixing: TextList,
    #[serde(default)]
    pub grammar_struct: TextList,
    #[serde(default, deserialize_with = "optional_list")]
    pub synonyms: Vec<NamedItemDto>,
    #[serde(default, deserialize_with = "optional_list")]
    pub antonym: Vec<NamedItemDto>,
    #[serde(default, deserialize_with = "optional_list")]
    pub zuci: Vec<NamedItemDto>,
    #[serde(default, deserialize_with = "optional_list")]
    pub liju: Vec<NamedItemDto>,
}

#[derive(Default, Deserialize)]
#[serde(untagged)]
pub enum TextList {
    Single(String),
    Multiple(Vec<String>),
    #[default]
    Null,
}

impl TextList {
    pub fn as_slice(&self) -> &[String] {
        match self {
            Self::Single(value) => slice::from_ref(value),
            Self::Multiple(values) => values,
            Self::Null => &[],
        }
    }
}

#[derive(Deserialize)]
#[serde(untagged)]
pub enum NamedItemDto {
    Named { name: Option<String> },
    Text(String),
}

impl NamedItemDto {
    pub fn text(&self) -> Option<&str> {
        match self {
            Self::Named { name } => name.as_deref(),
            Self::Text(value) => Some(value),
        }
    }
}

#[derive(Deserialize)]
#[serde(untagged)]
pub enum DetailDefinitionDto {
    Structured(DetailDto),
    Text(String),
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DetailDto {
    pub definition: Option<String>,
    #[serde(default, deserialize_with = "optional_list")]
    pub cite_list: Vec<NamedItemDto>,
}

fn optional_list<'de, D, T>(deserializer: D) -> Result<Vec<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    Ok(Option::<Vec<T>>::deserialize(deserializer)?.unwrap_or_default())
}

#[cfg(test)]
mod diagnostics_tests {
    use super::RawResponse;

    #[test]
    fn missing_errno_reports_shape_without_returning_payload_values() {
        let raw = RawResponse::parse(br#"{"code": 123, "message": "sensitive example"}"#).unwrap();
        let error = raw.decode().err().expect("missing errno must fail");
        let detail = error.to_string();
        assert!(detail.contains("lacks required errno"));
        assert!(detail.contains("code=true"));
        assert!(!detail.contains("sensitive example"));
    }
}
