use serde::{
    Deserialize, Deserializer, Serialize,
    de::{MapAccess, Visitor},
};
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt,
    path::Path,
};
use zipeek_data_protocol::SourceKind;

use crate::{
    error::{CompilerError, Result as CompilerResult},
    jsonl::json_error,
};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceRecord {
    pub snapshot_id: u32,
    pub record_id: u32,
    pub forms: Vec<String>,
    pub pinyin: Vec<String>,
    pub value: Value,
    pub references: Vec<CrossReference>,
}

impl SourceRecord {
    /// Source glosses other than recognised cross-references and standalone
    /// classifier annotations. Their semantic scope still requires review.
    pub fn meaning_glosses(&self) -> impl Iterator<Item = &str> {
        self.value["glosses"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .filter(move |gloss| {
                !gloss.trim_start().starts_with("CL:")
                    && !self
                        .references
                        .iter()
                        .any(|reference| reference.annotation.as_str() == *gloss)
            })
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CrossReference {
    pub annotation: String,
    pub kind: ReferenceKind,
    pub target: String,
    pub pinyin: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReferenceKind {
    Variant,
    OldVariant,
    AlternativeSpelling,
    Abbreviation,
    AbbreviatedTo,
    SeeAlso,
    Pronunciation,
    TaiwanPronunciation,
}

impl ReferenceKind {
    pub const fn prefix(self) -> &'static str {
        match self {
            Self::Variant => "variant of ",
            Self::OldVariant => "old variant of ",
            Self::AlternativeSpelling => "also written ",
            Self::Abbreviation => "abbr. for ",
            Self::AbbreviatedTo => "abbr. to ",
            Self::SeeAlso => "see ",
            Self::Pronunciation => "also pr. ",
            Self::TaiwanPronunciation => "Taiwan pr. ",
        }
    }

    pub const fn code(self) -> &'static str {
        match self {
            Self::Variant => "variant",
            Self::OldVariant => "old_variant",
            Self::AlternativeSpelling => "alternative_spelling",
            Self::Abbreviation => "abbreviation",
            Self::AbbreviatedTo => "abbreviated_to",
            Self::SeeAlso => "see_also",
            Self::Pronunciation => "pronunciation",
            Self::TaiwanPronunciation => "taiwan_pronunciation",
        }
    }

    /// Recognise the directional source annotation without treating a reference
    /// as a lexical definition. The original annotation remains in the record.
    pub fn annotation_target(self, annotation: &str) -> Option<&str> {
        let prefixes: &[&str] = match self {
            Self::Abbreviation => &[
                "abbr. for ",
                "abbr. of ",
                "abbr for ",
                "abbr of ",
                "abbreviation of ",
                "abbreviation for ",
            ],
            Self::AbbreviatedTo => &["abbr. to ", "abbr to ", "abbreviated to "],
            Self::SeeAlso => &["see also ", "see "],
            _ => return annotation.strip_prefix(self.prefix()),
        };
        prefixes
            .iter()
            .find_map(|prefix| annotation.strip_prefix(*prefix))
    }

    pub const fn is_orthographic_variant(self) -> bool {
        matches!(
            self,
            Self::Variant | Self::OldVariant | Self::AlternativeSpelling
        )
    }
}

pub fn numeric(value: &str) -> String {
    let value = value
        .split_whitespace()
        .map(|syllable| {
            let mut tone = None;
            let mut plain = String::new();
            for ch in syllable.to_lowercase().replace("u:", "v").chars() {
                let marked = "āáǎàēéěèīíǐìōóǒòūúǔùǖǘǚǜ".chars().position(|v| v == ch);
                if let Some(index) = marked {
                    plain.push(['a', 'e', 'i', 'o', 'u', 'v'][index / 4]);
                    tone = Some(index % 4 + 1);
                } else {
                    plain.push(if ch == 'ü' { 'v' } else { ch });
                }
            }
            if !plain.ends_with(|ch: char| ch.is_ascii_digit())
                && plain.chars().all(|ch| ch.is_ascii_alphabetic())
            {
                plain.push(char::from(b'0' + tone.unwrap_or(5) as u8));
            }
            plain
        })
        .collect::<Vec<_>>()
        .join(" ");
    zipeek_core::cedict::normalize_pronunciation(&value)
}

fn references(glosses: &[String], own: &str) -> Vec<CrossReference> {
    let mut result = Vec::new();
    for annotation in glosses {
        for kind in [
            ReferenceKind::OldVariant,
            ReferenceKind::Variant,
            ReferenceKind::AlternativeSpelling,
            ReferenceKind::Abbreviation,
            ReferenceKind::AbbreviatedTo,
            ReferenceKind::SeeAlso,
            ReferenceKind::Pronunciation,
            ReferenceKind::TaiwanPronunciation,
        ] {
            let Some(target) = kind.annotation_target(annotation) else {
                continue;
            };
            let pinyin = target
                .split_once('[')
                .and_then(|(_, rest)| rest.split_once(']'))
                .map(|(reading, _)| numeric(reading));
            let head = target.split(['[', ' ']).next().unwrap_or_default();
            let head = head.rsplit('|').next().unwrap_or_default();
            result.push(CrossReference {
                annotation: annotation.clone(),
                kind,
                target: if head.is_empty() {
                    own.into()
                } else {
                    head.into()
                },
                pinyin,
            });
            break;
        }
    }
    result
}

pub fn cedict(line: &str, record_id: u32) -> Result<SourceRecord, String> {
    let parsed = zipeek_core::cedict::parse(line).map_err(|error| error.to_string())?;
    let forms = vec![parsed.traditional, parsed.simplified];
    let pinyin = parsed.pronunciation;
    let glosses = parsed.glosses;
    let refs = references(&glosses, &forms[1]);
    Ok(SourceRecord {
        snapshot_id: 1,
        record_id,
        forms: forms.clone(),
        pinyin: vec![pinyin.clone()],
        value: serde_json::json!({"traditional":forms[0],"simplified":forms[1],"pinyin":pinyin,"glosses":glosses}),
        references: refs,
    })
}

pub fn json_record(
    snapshot_id: u32,
    record_id: u32,
    name: Option<String>,
    value: Value,
) -> SourceRecord {
    let mut forms = BTreeSet::new();
    if let Some(name) = name {
        forms.insert(name);
    }
    for key in ["simplified", "traditional", "traditional_chinese"] {
        if let Some(text) = value
            .get(key)
            .and_then(Value::as_str)
            .filter(|text| !text.is_empty())
        {
            forms.insert(text.into());
        }
    }
    let mut pinyin = Vec::new();
    if let Some(text) = value
        .get("pinyin")
        .or_else(|| value.get("拼音"))
        .and_then(Value::as_str)
    {
        pinyin.push(text.into());
    }
    if let Some(items) = value.get("forms").and_then(Value::as_array) {
        for form in items {
            if let Some(text) = form.get("traditional").and_then(Value::as_str) {
                forms.insert(text.into());
            }
            if let Some(text) = form
                .pointer("/transcriptions/numeric")
                .and_then(Value::as_str)
            {
                pinyin.push(text.into());
            }
        }
    }
    SourceRecord {
        snapshot_id,
        record_id,
        forms: forms.into_iter().collect(),
        pinyin,
        value,
        references: vec![],
    }
}

pub struct OrderedObject(pub Vec<(String, Value)>);

impl<'de> Deserialize<'de> for OrderedObject {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct OrderedVisitor;
        impl<'de> Visitor<'de> for OrderedVisitor {
            type Value = OrderedObject;
            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("an object with unique ordered source keys")
            }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let mut rows = Vec::new();
                let mut seen = BTreeSet::new();
                while let Some((key, value)) = map.next_entry::<String, Value>()? {
                    if !seen.insert(key.clone()) {
                        return Err(serde::de::Error::custom("duplicate source key"));
                    }
                    rows.push((key, value));
                }
                Ok(OrderedObject(rows))
            }
        }
        deserializer.deserialize_map(OrderedVisitor)
    }
}

fn ordinal(position: usize, path: &Path) -> CompilerResult<u32> {
    u32::try_from(position)
        .ok()
        .and_then(|value| value.checked_add(1))
        .ok_or_else(|| CompilerError::Input {
            path: path.to_path_buf(),
            reason: "source ordinal overflow".into(),
        })
}

pub fn parse_source(
    kind: SourceKind,
    id: u32,
    path: &Path,
    bytes: &[u8],
) -> CompilerResult<Vec<SourceRecord>> {
    match kind {
        SourceKind::CcCedict => {
            let text = std::str::from_utf8(bytes).map_err(|error| CompilerError::Input {
                path: path.to_path_buf(),
                reason: error.to_string(),
            })?;
            text.lines()
                .filter(|line| !line.trim().is_empty() && !line.trim_start().starts_with('#'))
                .enumerate()
                .map(|(position, line)| {
                    cedict(line, ordinal(position, path)?).map_err(|reason| CompilerError::Input {
                        path: path.to_path_buf(),
                        reason,
                    })
                })
                .collect()
        }
        SourceKind::Idioms => {
            let object: OrderedObject =
                serde_json::from_slice(bytes).map_err(|error| json_error(path, error))?;
            object
                .0
                .into_iter()
                .enumerate()
                .map(|(position, (name, value))| {
                    Ok(json_record(id, ordinal(position, path)?, Some(name), value))
                })
                .collect()
        }
        SourceKind::Proverbs => {
            let mut reader = csv::Reader::from_reader(bytes);
            let headers = reader.headers().map_err(|source| CompilerError::Csv {
                path: path.to_path_buf(),
                source,
            })?;
            if !headers.iter().any(|header| header == "dataset_entry_id") {
                return Err(CompilerError::Input {
                    path: path.to_path_buf(),
                    reason: "missing dataset_entry_id header".into(),
                });
            }
            reader
                .deserialize::<BTreeMap<String, String>>()
                .enumerate()
                .map(|(position, row)| {
                    let row = row.map_err(|source| CompilerError::Csv {
                        path: path.to_path_buf(),
                        source,
                    })?;
                    Ok(json_record(
                        id,
                        ordinal(position, path)?,
                        None,
                        serde_json::json!(row),
                    ))
                })
                .collect()
        }
        SourceKind::Hsk => {
            let rows: Vec<Value> =
                serde_json::from_slice(bytes).map_err(|error| json_error(path, error))?;
            rows.into_iter()
                .enumerate()
                .map(|(position, value)| Ok(json_record(id, ordinal(position, path)?, None, value)))
                .collect()
        }
    }
}
