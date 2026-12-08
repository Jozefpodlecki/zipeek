use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::lookup::{SourceRecord, numeric};

pub const SNAPSHOT_ID: u32 = 1;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Spelling {
    pub simplified: String,
    pub traditional: String,
    pub pinyin: String,
}

impl Spelling {
    pub fn new(simplified: &str, traditional: &str, pinyin: &str) -> Self {
        Self {
            simplified: simplified.into(),
            traditional: traditional.into(),
            pinyin: numeric(pinyin),
        }
    }

    pub fn valid(&self) -> bool {
        !self.simplified.trim().is_empty()
            && !self.traditional.trim().is_empty()
            && !self.pinyin.trim().is_empty()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct AnnotationKey {
    pub record_id: u32,
    pub gloss_index: usize,
    pub annotation_index: usize,
    pub classifier_index: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Scope {
    Record,
    Gloss,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceAssociation {
    pub source_snapshot_id: u32,
    pub source_record_id: u32,
    pub gloss_index: usize,
    pub annotation_index: usize,
    pub classifier_index: usize,
    pub noun_simplified: String,
    pub noun_traditional: String,
    pub noun_pinyin: String,
    pub classifier_simplified: String,
    pub classifier_traditional: String,
    pub classifier_pinyin: String,
    pub scope: Scope,
    pub source_gloss: String,
    pub annotation: String,
}

impl SourceAssociation {
    pub fn key(&self) -> AnnotationKey {
        AnnotationKey {
            record_id: self.source_record_id,
            gloss_index: self.gloss_index,
            annotation_index: self.annotation_index,
            classifier_index: self.classifier_index,
        }
    }

    pub fn noun(&self) -> Spelling {
        Spelling::new(
            &self.noun_simplified,
            &self.noun_traditional,
            &self.noun_pinyin,
        )
    }

    pub fn classifier(&self) -> Spelling {
        Spelling::new(
            &self.classifier_simplified,
            &self.classifier_traditional,
            &self.classifier_pinyin,
        )
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClassifierRow {
    pub simplified: String,
    pub traditional: String,
    pub pinyin: String,
    pub association_count: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum ParseIssue {
    #[error("missing or invalid headword, reading or gloss list")]
    InvalidRecord,
    #[error(
        "classifier marker is neither a standalone CL: annotation nor a parenthesized (CL:...) annotation"
    )]
    Marker,
    #[error("unterminated parenthesized classifier annotation")]
    Unterminated,
    #[error("invalid classifier spelling or numbered reading: {token:?}")]
    InvalidClassifier { token: String },
}

fn annotation_lists(gloss: &str) -> Result<Vec<(Scope, &str)>, ParseIssue> {
    if let Some(payload) = gloss.strip_prefix("CL:") {
        return Ok(vec![(Scope::Record, payload)]);
    }
    let mut result = Vec::new();
    let mut remaining = gloss;
    while let Some((prefix, suffix)) = remaining.split_once("CL:") {
        if !prefix.ends_with('(') {
            return Err(ParseIssue::Marker);
        }
        let (payload, rest) = suffix.split_once(')').ok_or(ParseIssue::Unterminated)?;
        result.push((Scope::Gloss, payload));
        remaining = rest;
    }
    Ok(result)
}

fn classifier_spelling(token: &str) -> Result<Spelling, ParseIssue> {
    let invalid = || ParseIssue::InvalidClassifier {
        token: token.into(),
    };
    let (forms, reading) = token.split_once('[').ok_or_else(invalid)?;
    let reading = reading.strip_suffix(']').ok_or_else(invalid)?;
    let (traditional, simplified) = forms.split_once('|').unwrap_or((forms, forms));
    let valid_form = |form: &str| {
        !form.is_empty()
            && !form
                .chars()
                .any(|ch| ch.is_whitespace() || matches!(ch, '[' | ']' | '|' | ','))
    };
    let pinyin = numeric(reading);
    let valid_reading = !pinyin.is_empty()
        && pinyin.split_whitespace().all(|syllable| {
            let Some((tone, letters)) = syllable.as_bytes().split_last() else {
                return false;
            };
            matches!(*tone, b'1'..=b'5')
                && !letters.is_empty()
                && letters.iter().all(u8::is_ascii_lowercase)
        });
    if !valid_form(traditional) || !valid_form(simplified) || !valid_reading {
        return Err(invalid());
    }
    Ok(Spelling::new(simplified, traditional, &pinyin))
}

fn record_associations(record: &SourceRecord) -> Result<Vec<SourceAssociation>, ParseIssue> {
    let invalid = || ParseIssue::InvalidRecord;
    let glosses = record
        .value
        .get("glosses")
        .and_then(|value| value.as_array())
        .ok_or_else(invalid)?;
    let mut rows = Vec::new();
    for (gloss_index, gloss) in glosses.iter().enumerate() {
        let gloss = gloss.as_str().ok_or_else(invalid)?;
        let annotations = annotation_lists(gloss)?;
        if annotations.is_empty() {
            continue;
        }
        let traditional = record
            .value
            .get("traditional")
            .and_then(|value| value.as_str())
            .ok_or_else(invalid)?;
        let simplified = record
            .value
            .get("simplified")
            .and_then(|value| value.as_str())
            .ok_or_else(invalid)?;
        let reading = record
            .value
            .get("pinyin")
            .and_then(|value| value.as_str())
            .ok_or_else(invalid)?;
        let noun = Spelling::new(simplified, traditional, reading);
        if !noun.valid() {
            return Err(invalid());
        }
        for (annotation_index, (scope, payload)) in annotations.into_iter().enumerate() {
            for (classifier_index, token) in payload.split(',').map(str::trim).enumerate() {
                let classifier = classifier_spelling(token)?;
                rows.push(SourceAssociation {
                    source_snapshot_id: record.snapshot_id,
                    source_record_id: record.record_id,
                    gloss_index,
                    annotation_index,
                    classifier_index,
                    noun_simplified: noun.simplified.clone(),
                    noun_traditional: noun.traditional.clone(),
                    noun_pinyin: noun.pinyin.clone(),
                    classifier_simplified: classifier.simplified,
                    classifier_traditional: classifier.traditional,
                    classifier_pinyin: classifier.pinyin,
                    scope,
                    source_gloss: gloss.into(),
                    annotation: token.into(),
                });
            }
        }
    }
    Ok(rows)
}

#[derive(Debug, Error)]
#[error("CC-CEDICT record {record_id}: {source}")]
pub struct AnnotationError {
    pub record_id: u32,
    #[source]
    pub source: ParseIssue,
}

pub struct Catalogue {
    pub classifiers: Vec<ClassifierRow>,
    pub associations: Vec<SourceAssociation>,
    pub annotated_records: usize,
}

impl Catalogue {
    pub fn build(records: &[SourceRecord]) -> Result<Self, AnnotationError> {
        let mut associations = Vec::new();
        let mut counts = BTreeMap::<Spelling, usize>::new();
        let mut annotated_records = BTreeSet::new();
        for record in records {
            let rows = record_associations(record).map_err(|source| AnnotationError {
                record_id: record.record_id,
                source,
            })?;
            for row in rows {
                annotated_records.insert(row.source_record_id);
                *counts.entry(row.classifier()).or_default() += 1;
                associations.push(row);
            }
        }
        associations.sort_unstable_by_key(SourceAssociation::key);
        let classifiers = counts
            .into_iter()
            .map(|(spelling, association_count)| ClassifierRow {
                simplified: spelling.simplified,
                traditional: spelling.traditional,
                pinyin: spelling.pinyin,
                association_count,
            })
            .collect();
        Ok(Self {
            classifiers,
            associations,
            annotated_records: annotated_records.len(),
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::lookup::cedict;

    use super::{Catalogue, Scope};

    #[test]
    fn preserves_standalone_and_multiple_inline_annotations() {
        let record = cedict("望遠鏡 望远镜 [wang4 yuan3 jing4] /telescope (CL:部[bu4]); binoculars (CL:副[fu4])/CL:個|个[ge4],臺|台[tai2]/", 8).unwrap();
        let catalogue = Catalogue::build(&[record]).unwrap();
        assert_eq!(catalogue.associations.len(), 4);
        assert_eq!(catalogue.annotated_records, 1);
        assert_eq!(catalogue.associations[0].scope, Scope::Gloss);
        assert_eq!(catalogue.associations[1].annotation_index, 1);
        assert_eq!(catalogue.associations[1].classifier_simplified, "副");
        assert_eq!(catalogue.associations[2].scope, Scope::Record);
        assert_eq!(catalogue.associations[3].classifier_traditional, "臺");
        assert_eq!(catalogue.associations[3].classifier_index, 1);
    }

    #[test]
    fn normalizes_umlaut_without_losing_original_annotation() {
        let record = cedict("煙 烟 [yan1] /smoke (CL:縷|缕[lu:3])/", 2).unwrap();
        let catalogue = Catalogue::build(&[record]).unwrap();
        assert_eq!(catalogue.associations[0].classifier_pinyin, "lv3");
        assert_eq!(catalogue.associations[0].annotation, "縷|缕[lu:3]");
    }

    #[test]
    fn malformed_annotation_does_not_disappear_silently() {
        let record = cedict("書 书 [shu1] /book (CL:本[ben3]/", 9).unwrap();
        assert_eq!(Catalogue::build(&[record]).err().unwrap().record_id, 9);
    }
}
