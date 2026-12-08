use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::lookup::{CrossReference, ReferenceKind, SourceRecord, numeric};

use super::ReconciliationIssue;

type RecordId = u32;

/// Source assertions are not canonical sense links. Keep the direction, original
/// annotation and lookup result even when automatic grouping is not permitted.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Relationship {
    pub kind: ReferenceKind,
    pub annotation: String,
    pub resolution: Resolution,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case", deny_unknown_fields)]
pub enum Resolution {
    Resolved { target_record: RecordId },
    Unresolved { issue: ReconciliationIssue },
}

struct Target<'a> {
    spelling: &'a str,
    traditional: Option<&'a str>,
    reading: Option<String>,
}

fn target<'a>(
    reference: &'a CrossReference,
    record: &'a SourceRecord,
) -> Result<Target<'a>, ReconciliationIssue> {
    let annotation = reference
        .kind
        .annotation_target(&reference.annotation)
        .ok_or(ReconciliationIssue::InvalidTarget)?
        .trim();
    let (forms, reading) = match annotation.split_once('[') {
        Some((forms, tail)) => {
            let reading = tail
                .strip_suffix(']')
                .filter(|value| !value.trim().is_empty() && !value.contains(['[', ']']))
                .ok_or(ReconciliationIssue::InvalidTarget)?;
            (forms.trim(), Some(numeric(reading)))
        }
        None => (annotation, None),
    };
    let reading = if reference.kind.is_orthographic_variant() {
        let own = record
            .pinyin
            .first()
            .ok_or(ReconciliationIssue::InvalidTarget)?;
        let own = numeric(own);
        if let Some(target) = &reading
            && target != &own
        {
            return Err(ReconciliationIssue::DifferentReading {
                reading: own,
                target_reading: target.clone(),
            });
        }
        Some(own)
    } else {
        reading
    };
    // Pronunciation annotations can refer to the record's own spelling.
    let forms = if forms.is_empty()
        && matches!(
            reference.kind,
            ReferenceKind::Pronunciation | ReferenceKind::TaiwanPronunciation
        )
        && reading.is_some()
    {
        record.value["simplified"]
            .as_str()
            .ok_or(ReconciliationIssue::InvalidTarget)?
    } else {
        forms
    };
    if forms.is_empty()
        || forms.chars().any(char::is_whitespace)
        || forms.contains([']', '[', ',', ';', ':', '(', ')', '，', '；', '。'])
    {
        return Err(ReconciliationIssue::InvalidTarget);
    }
    let (spelling, traditional) = match forms.split_once('|') {
        Some((traditional, simplified))
            if !traditional.is_empty() && !simplified.is_empty() && !simplified.contains('|') =>
        {
            (simplified, Some(traditional))
        }
        Some(_) => return Err(ReconciliationIssue::InvalidTarget),
        None => (forms, None),
    };
    Ok(Target {
        spelling,
        traditional,
        reading,
    })
}

pub fn resolve(
    record: &SourceRecord,
    reference: &CrossReference,
    representative: RecordId,
    by_form: &BTreeMap<String, BTreeSet<RecordId>>,
    records: &BTreeMap<RecordId, &SourceRecord>,
) -> Relationship {
    let resolution = match resolve_target(record, reference, representative, by_form, records) {
        Ok(target_record) => Resolution::Resolved { target_record },
        Err(issue) => Resolution::Unresolved { issue },
    };
    Relationship {
        kind: reference.kind,
        annotation: reference.annotation.clone(),
        resolution,
    }
}

fn resolve_target(
    record: &SourceRecord,
    reference: &CrossReference,
    representative: RecordId,
    by_form: &BTreeMap<String, BTreeSet<RecordId>>,
    records: &BTreeMap<RecordId, &SourceRecord>,
) -> Result<RecordId, ReconciliationIssue> {
    let target = target(reference, record)?;
    let mut candidates: Vec<_> = by_form
        .get(target.spelling)
        .into_iter()
        .flatten()
        .copied()
        .filter(|id| {
            records.get(id).is_some_and(|record| {
                target.traditional.is_none_or(|traditional| {
                    record.value["traditional"].as_str() == Some(traditional)
                        && record.value["simplified"].as_str() == Some(target.spelling)
                }) && target.reading.as_ref().is_none_or(|reading| {
                    record
                        .pinyin
                        .first()
                        .is_some_and(|value| numeric(value).as_str() == reading.as_str())
                })
            })
        })
        .collect();
    if reference.kind.is_orthographic_variant()
        && record.references.len() == 1
        && record.value["glosses"].as_array().map(Vec::len) == Some(1)
    {
        let had_self = candidates.contains(&representative);
        candidates.retain(|id| *id != representative);
        if had_self && candidates.is_empty() {
            return Err(ReconciliationIssue::Cycle {
                record_id: representative,
            });
        }
    }
    let reading = target.reading.unwrap_or_default();
    match candidates.as_slice() {
        [id] => Ok(*id),
        [] => Err(ReconciliationIssue::MissingTarget {
            target: target.spelling.to_owned(),
            reading,
        }),
        _ => Err(ReconciliationIssue::AmbiguousTarget {
            target: target.spelling.to_owned(),
            reading,
            candidates,
        }),
    }
}
