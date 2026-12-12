use super::ingestion;
use super::{
    LexicalImportError,
    ingestion::{IngestionSummary, RawRecord, allocate, entry, identity, source},
};
use crate::database::GeneratorDatabase;
use crate::staged_csv::StagedCsv;
use serde_json::Value;
use std::collections::BTreeSet;
use std::iter;
use std::slice;
use std::str;
use std::{collections::BTreeMap, fs, path::Path};
use zipeek_assets::sha256_hex;
use zipeek_core::{
    cedict::{Record, normalize_pronunciation},
    normalize_for_comparison,
};
use zipeek_data_protocol::{Dictionary, HskMembership, LexicalEntry, SourceKind, SourceSnapshot};
use zipeek_db::native::Parameters;

pub struct Allocation<'a> {
    pub entries: &'a mut BTreeMap<String, u32>,
    pub senses: &'a mut BTreeMap<String, u32>,
    pub entry_high: &'a mut u32,
    pub sense_high: &'a mut u32,
}

fn failure(message: impl Into<String>) -> LexicalImportError {
    LexicalImportError::Source(message.into())
}

fn checked_source(root: &Path, snapshot: &SourceSnapshot) -> Result<Vec<u8>, LexicalImportError> {
    let path = root.join(snapshot.input_relative_path());
    let bytes = fs::read(&path).map_err(|source| LexicalImportError::Read { path, source })?;
    if sha256_hex(&bytes) != snapshot.sha256 {
        return Err(failure(format!(
            "source fingerprint mismatch: {}",
            snapshot.filename
        )));
    }
    Ok(bytes)
}

struct JsonRecord {
    key: Option<String>,
    raw: String,
    line: u32,
}

fn json_records(text: &str) -> Result<Vec<JsonRecord>, LexicalImportError> {
    let mut result = Vec::new();
    let mut depth = 0;
    let mut quoted = false;
    let mut escaped = false;
    let mut string_start = 0;
    let mut key = None;
    let mut start = 0;
    let mut line = 1;
    let mut start_line = 1;
    let object = text.trim_start().starts_with('{');
    for (index, byte) in text.bytes().enumerate() {
        if byte == b'\n' {
            line += 1;
        }
        if quoted {
            if escaped {
                escaped = false;
            } else if byte == b'\\' {
                escaped = true;
            } else if byte == b'"' {
                quoted = false;
                if object && depth == 1 {
                    key = Some(serde_json::from_str(&text[string_start..=index])?);
                }
            }
            continue;
        }
        match byte {
            b'"' => {
                quoted = true;
                string_start = index;
            }
            b'{' | b'[' => {
                if depth == 1 && byte == b'{' {
                    start = index;
                    start_line = line;
                }
                depth += 1;
            }
            b'}' | b']' => {
                if depth == 2 && byte == b'}' {
                    result.push(JsonRecord {
                        key: key.take(),
                        raw: text[start..=index].to_owned(),
                        line: start_line,
                    });
                }
                depth -= 1;
            }
            _ => {}
        }
    }
    if depth != 0 || quoted {
        return Err(failure("unterminated supplementary JSON source"));
    }
    Ok(result)
}

struct IdentityIndex(BTreeMap<String, Vec<usize>>);

impl IdentityIndex {
    fn new(dictionary: &Dictionary) -> Self {
        let mut index = Self(BTreeMap::new());
        for (position, entry) in dictionary.entries.iter().enumerate() {
            index.insert(position, entry);
        }
        index
    }

    fn insert(&mut self, position: usize, entry: &LexicalEntry) {
        for form in iter::once((&entry.simplified, &entry.traditional)).chain(
            entry
                .forms
                .iter()
                .map(|form| (&form.simplified, &form.traditional)),
        ) {
            for written in [form.0, form.1] {
                let values = self.0.entry(written.clone()).or_default();
                if !values.contains(&position) {
                    values.push(position);
                }
            }
        }
    }
}

fn matching(
    dictionary: &Dictionary,
    index: &IdentityIndex,
    simplified: &str,
    traditional: &str,
    pinyin: Option<&str>,
) -> Vec<usize> {
    let mut candidates = index.0.get(simplified).cloned().unwrap_or_default();
    candidates.extend(index.0.get(traditional).into_iter().flatten());
    candidates.sort_unstable();
    candidates.dedup();
    candidates
        .into_iter()
        .filter(|position| {
            let entry = &dictionary.entries[*position];
            let forms = iter::once((
                entry.simplified.as_str(),
                entry.traditional.as_str(),
                entry.pinyin.as_str(),
            ))
            .chain(entry.forms.iter().map(|form| {
                (
                    form.simplified.as_str(),
                    form.traditional.as_str(),
                    form.pinyin.as_str(),
                )
            }));
            forms.into_iter().any(|(simple, trad, reading)| {
                ((simple == simplified && trad == traditional)
                    || (simplified == traditional && (simple == simplified || trad == traditional)))
                    && pinyin.is_none_or(|pinyin| {
                        normalize_for_comparison(reading) == normalize_for_comparison(pinyin)
                    })
            })
        })
        .collect()
}

fn create(
    record: &Record,
    kind: &str,
    evidence: &zipeek_data_protocol::SourceReference,
    allocation: &mut Allocation<'_>,
) -> Result<LexicalEntry, LexicalImportError> {
    let key = identity(
        &record.simplified,
        &record.traditional,
        &record.pronunciation,
    );
    let id = allocate(allocation.entries, key.clone(), allocation.entry_high)?;
    let mut senses = Vec::new();
    let mut seen = BTreeSet::new();
    for gloss in &record.glosses {
        if !seen.insert(gloss) {
            continue;
        }
        let sense_id = allocate(
            allocation.senses,
            format!("{key}\t{gloss}"),
            allocation.sense_high,
        )?;
        senses.push(serde_json::json!({"id":sense_id,"glosses":[gloss],"sources":[evidence]}));
    }
    let mut created = entry(record, id, senses, slice::from_ref(evidence))?;
    created.kind = serde_json::from_value(Value::String(kind.into()))?;
    Ok(created)
}

fn hsk(
    dictionary: &mut Dictionary,
    index: &mut IdentityIndex,
    root: &Path,
    allocation: &mut Allocation<'_>,
    raw: &mut Vec<RawRecord>,
    summary: &mut IngestionSummary,
) -> Result<(), LexicalImportError> {
    let snapshot = dictionary
        .source_snapshots
        .iter()
        .find(|snapshot| snapshot.kind == SourceKind::Hsk)
        .cloned()
        .ok_or_else(|| failure("missing HSK snapshot"))?;
    let bytes = checked_source(root, &snapshot)?;
    let text = str::from_utf8(&bytes).map_err(|error| failure(error.to_string()))?;
    let _: Vec<Value> = serde_json::from_str(text)?;
    let records = json_records(text)?;
    if records.len() != snapshot.record_count as usize {
        return Err(failure("HSK count mismatch"));
    }
    for (ordinal, record) in records.into_iter().enumerate() {
        summary.hsk_records += 1;
        let value: Value = serde_json::from_str(&record.raw)?;
        let evidence = source(snapshot.id.get(), ordinal as u32 + 1)?;
        let mut membership = HskMembership {
            hsk2: None,
            hsk3: None,
        };
        for level in value["level"].as_array().into_iter().flatten() {
            let level = level.as_str().ok_or_else(|| failure("invalid HSK level"))?;
            if let Some(band) = level.strip_prefix("old-") {
                membership.hsk2 = Some(
                    band.parse::<i32>()
                        .ok()
                        .and_then(|band| band.try_into().ok())
                        .ok_or_else(|| failure("invalid HSK2 band"))?,
                );
            } else if let Some(band) = level.strip_prefix("new-") {
                membership.hsk3 = Some(
                    band.trim_end_matches('+')
                        .parse::<i32>()
                        .ok()
                        .and_then(|band| band.try_into().ok())
                        .ok_or_else(|| failure("invalid HSK3 band"))?,
                );
            } else {
                return Err(failure("unknown HSK scale"));
            }
        }
        let mut owners = Vec::new();
        for form in value["forms"].as_array().into_iter().flatten() {
            let Some(simple) = value["simplified"].as_str() else {
                continue;
            };
            let Some(traditional) = form["traditional"].as_str() else {
                continue;
            };
            let Some(reading) = form
                .pointer("/transcriptions/numeric")
                .and_then(Value::as_str)
            else {
                continue;
            };
            let matches = matching(dictionary, index, simple, traditional, Some(reading));
            let owner = match matches.as_slice() {
                [owner] => {
                    summary.hsk_matched += 1;
                    *owner
                }
                [] => {
                    let glosses: Vec<_> = form["meanings"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(Value::as_str)
                        .filter(|gloss| {
                            !gloss.trim().is_empty()
                                && ingestion::reference(gloss).is_none()
                                && !gloss.starts_with("CL:")
                        })
                        .map(str::to_owned)
                        .collect();
                    if glosses.is_empty() {
                        continue;
                    }
                    let record = Record {
                        simplified: simple.into(),
                        traditional: traditional.into(),
                        pronunciation: reading.into(),
                        normalized: normalize_pronunciation(reading),
                        display: String::new(),
                        glosses,
                    };
                    dictionary
                        .entries
                        .push(create(&record, "word", &evidence, allocation)?);
                    index.insert(
                        dictionary.entries.len() - 1,
                        dictionary
                            .entries
                            .last()
                            .ok_or_else(|| failure("missing inserted HSK entry"))?,
                    );
                    summary.hsk_created += 1;
                    dictionary.entries.len() - 1
                }
                _ => {
                    summary.hsk_ambiguous += 1;
                    continue;
                }
            };
            let entry = &mut dictionary.entries[owner];
            if entry.simplified != simple
                || entry.traditional != traditional
                || normalize_for_comparison(&entry.pinyin) != normalize_for_comparison(reading)
            {
                if let Some(form) = entry.forms.iter_mut().find(|form| {
                    form.simplified == simple
                        && form.traditional == traditional
                        && normalize_for_comparison(&form.pinyin)
                            == normalize_for_comparison(reading)
                }) {
                    let existing = form.hsk.get_or_insert(HskMembership {
                        hsk2: None,
                        hsk3: None,
                    });
                    if existing
                        .hsk2
                        .zip(membership.hsk2)
                        .is_some_and(|(old, new)| old != new)
                        || existing
                            .hsk3
                            .zip(membership.hsk3)
                            .is_some_and(|(old, new)| old != new)
                    {
                        summary.hsk_ambiguous += 1;
                        continue;
                    }
                    existing.hsk2 = existing.hsk2.or(membership.hsk2);
                    existing.hsk3 = existing.hsk3.or(membership.hsk3);
                    if !form.sources.contains(&evidence) {
                        form.sources.push(evidence.clone());
                    }
                }
                owners.push(entry.id.get());
                continue;
            }
            if let Some(existing) = &entry.hsk {
                if existing
                    .hsk2
                    .zip(membership.hsk2)
                    .is_some_and(|(old, new)| old != new)
                    || existing
                        .hsk3
                        .zip(membership.hsk3)
                        .is_some_and(|(old, new)| old != new)
                {
                    summary.hsk_ambiguous += 1;
                    continue;
                }
            }
            let existing = entry.hsk.get_or_insert(HskMembership {
                hsk2: None,
                hsk3: None,
            });
            existing.hsk2 = existing.hsk2.or(membership.hsk2);
            existing.hsk3 = existing.hsk3.or(membership.hsk3);
            if entry.frequency_rank.is_none() {
                entry.frequency_rank = value["frequency"]
                    .as_u64()
                    .and_then(|rank| u32::try_from(rank).ok())
                    .filter(|rank| *rank > 0);
            }
            if !entry.sources.contains(&evidence) {
                entry.sources.push(evidence.clone());
            }
            owners.push(entry.id.get());
        }
        owners.sort_unstable();
        owners.dedup();
        let owner = if owners.len() == 1 {
            owners.first().copied()
        } else {
            None
        };
        raw.push(RawRecord {
            snapshot: snapshot.id.get(),
            ordinal: ordinal as u32 + 1,
            line: record.line,
            text: record.raw,
            status: if owner.is_some() { "hsk" } else { "unresolved" }.into(),
            entry: owner,
        });
    }
    Ok(())
}

fn idioms(
    dictionary: &mut Dictionary,
    index: &mut IdentityIndex,
    root: &Path,
    allocation: &mut Allocation<'_>,
    raw: &mut Vec<RawRecord>,
    summary: &mut IngestionSummary,
) -> Result<(), LexicalImportError> {
    let snapshot = dictionary
        .source_snapshots
        .iter()
        .find(|snapshot| snapshot.kind == SourceKind::Idioms)
        .cloned()
        .ok_or_else(|| failure("missing idiom snapshot"))?;
    let bytes = checked_source(root, &snapshot)?;
    let text = str::from_utf8(&bytes).map_err(|error| failure(error.to_string()))?;
    let _: Value = serde_json::from_str(text)?;
    let records = json_records(text)?;
    if records.len() != snapshot.record_count as usize {
        return Err(failure("idiom count mismatch"));
    }
    for (ordinal, record) in records.into_iter().enumerate() {
        summary.idiom_records += 1;
        let value: Value = serde_json::from_str(&record.raw)?;
        let written = record
            .key
            .as_deref()
            .ok_or_else(|| failure("missing idiom written form"))?;
        let reading = value["拼音"].as_str();
        let matches = matching(dictionary, index, written, written, reading);
        let owner = if let [owner] = matches.as_slice() {
            let entry = &mut dictionary.entries[*owner];
            let evidence = source(snapshot.id.get(), ordinal as u32 + 1)?;
            if !entry.sources.contains(&evidence) {
                entry.sources.push(evidence);
            }
            summary.idiom_matched += 1;
            Some(entry.id.get())
        } else if matches.is_empty()
            && reading.is_some_and(|reading| !reading.trim().is_empty())
            && value["解释"]
                .as_str()
                .is_some_and(|text| !text.trim().is_empty())
        {
            let evidence = source(snapshot.id.get(), ordinal as u32 + 1)?;
            let pronunciation = normalize_pronunciation(reading.unwrap_or_default());
            let record = Record {
                simplified: written.into(),
                traditional: written.into(),
                pronunciation: pronunciation.clone(),
                normalized: pronunciation,
                display: String::new(),
                glosses: Vec::new(),
            };
            let key = identity(written, written, &record.pronunciation);
            let id = allocate(allocation.entries, key.clone(), allocation.entry_high)?;
            let sense = allocate(
                allocation.senses,
                format!("{key}\tzh:{}", value["解释"].as_str().unwrap_or_default()),
                allocation.sense_high,
            )?;
            let created = entry(
                &record,
                id,
                vec![
                    serde_json::json!({"id":sense,"definition_zh":value["解释"],"sources":[evidence.clone()]}),
                ],
                &[evidence],
            )?;
            dictionary.entries.push(created);
            let created = dictionary
                .entries
                .last_mut()
                .ok_or_else(|| failure("missing idiom insertion"))?;
            created.kind = zipeek_data_protocol::EntryKind::FixedPhrase;
            index.insert(
                dictionary.entries.len() - 1,
                dictionary
                    .entries
                    .last()
                    .ok_or_else(|| failure("missing idiom identity"))?,
            );
            summary.idiom_created += 1;
            Some(id)
        } else {
            summary.supplementary_unresolved += 1;
            None
        };
        raw.push(RawRecord {
            snapshot: snapshot.id.get(),
            ordinal: ordinal as u32 + 1,
            line: record.line,
            text: format!("{}:{}", serde_json::to_string(written)?, record.raw),
            status: if owner.is_some() {
                "evidence"
            } else {
                "unresolved"
            }
            .into(),
            entry: owner,
        });
    }
    Ok(())
}

pub fn reconcile(
    dictionary: &mut Dictionary,
    root: &Path,
    mut allocation: Allocation<'_>,
    raw: &mut Vec<RawRecord>,
    summary: &mut IngestionSummary,
) -> Result<(), LexicalImportError> {
    let mut index = IdentityIndex::new(dictionary);
    hsk(dictionary, &mut index, root, &mut allocation, raw, summary)?;
    idioms(dictionary, &mut index, root, &mut allocation, raw, summary)?;
    proverbs(dictionary, &mut index, root, &mut allocation, raw, summary)
}

fn csv_records(text: &str) -> Vec<(u32, &str)> {
    let mut result = Vec::new();
    let mut quoted = false;
    let mut start = 0;
    let mut line = 1;
    let mut start_line = 1;
    for (index, byte) in text.bytes().enumerate() {
        if byte == b'"' {
            quoted = !quoted;
        }
        if byte == b'\n' {
            line += 1;
            if !quoted {
                result.push((start_line, text[start..index].trim_end_matches('\r')));
                start = index + 1;
                start_line = line;
            }
        }
    }
    if start < text.len() {
        result.push((start_line, &text[start..]));
    }
    result
}

fn proverbs(
    dictionary: &mut Dictionary,
    index: &mut IdentityIndex,
    root: &Path,
    allocation: &mut Allocation<'_>,
    raw: &mut Vec<RawRecord>,
    summary: &mut IngestionSummary,
) -> Result<(), LexicalImportError> {
    let snapshot = dictionary
        .source_snapshots
        .iter()
        .find(|snapshot| snapshot.kind == SourceKind::Proverbs)
        .cloned()
        .ok_or_else(|| failure("missing proverb snapshot"))?;
    let bytes = checked_source(root, &snapshot)?;
    let text = str::from_utf8(&bytes).map_err(|error| failure(error.to_string()))?;
    let records = csv_records(text);
    let staged = StagedCsv::new(&bytes).map_err(|error| failure(error.to_string()))?;
    let database = GeneratorDatabase::open().map_err(|error| failure(error.to_string()))?;
    let sql = format!(
        "SELECT to_json(source)::VARCHAR FROM read_csv('{}', header = true, all_varchar = true) AS source",
        staged
            .escaped_path()
            .map_err(|error| failure(error.to_string()))?
    );
    let mut result = database.connection().query(&sql, Parameters::None)?;
    let mut ordinal = 0;
    while let Some(chunk) = result.next_chunk()? {
        let vector = chunk.get_vector_at::<String>(0)?;
        let reader = vector.reader()?;
        for value in reader.iter() {
            let value: Value =
                serde_json::from_str(value.ok_or_else(|| failure("null proverb source"))?)?;
            ordinal += 1;
            summary.proverb_records += 1;
            let written = value["traditional_chinese"]
                .as_str()
                .unwrap_or_default()
                .trim();
            let english = value["english_translation"]
                .as_str()
                .unwrap_or_default()
                .trim();
            let matches = matching(dictionary, index, written, written, None);
            let owner = if let [owner] = matches.as_slice() {
                let evidence = source(snapshot.id.get(), ordinal)?;
                dictionary.entries[*owner].sources.push(evidence);
                summary.proverb_matched += 1;
                Some(dictionary.entries[*owner].id.get())
            } else if matches.is_empty() && !written.is_empty() && !english.is_empty() {
                let reading = value["pinyin"].as_str().unwrap_or_default();
                let record = Record {
                    simplified: written.into(),
                    traditional: written.into(),
                    pronunciation: reading.into(),
                    normalized: normalize_pronunciation(reading),
                    display: String::new(),
                    glosses: vec![english.into()],
                };
                let evidence = source(snapshot.id.get(), ordinal)?;
                let created = create(&record, "proverb", &evidence, allocation)?;
                let id = created.id.get();
                dictionary.entries.push(created);
                index.insert(
                    dictionary.entries.len() - 1,
                    dictionary
                        .entries
                        .last()
                        .ok_or_else(|| failure("missing inserted proverb"))?,
                );
                summary.proverb_created += 1;
                Some(id)
            } else {
                summary.supplementary_unresolved += 1;
                None
            };
            let (line, text) = *records
                .get(ordinal as usize)
                .ok_or_else(|| failure("CSV raw record alignment failed"))?;
            raw.push(RawRecord {
                snapshot: snapshot.id.get(),
                ordinal,
                line,
                text: text.into(),
                status: if owner.is_some() {
                    "proverb"
                } else {
                    "unresolved"
                }
                .into(),
                entry: owner,
            });
        }
    }
    if ordinal != snapshot.record_count {
        return Err(failure("proverb source count mismatch"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raw_json_preserves_source_order_escapes_and_multiline_locations() {
        let records =
            json_records("{\n\"z\":{\"text\":\"}\\\"\"},\n\"a\":{\"array\":[{\"x\":1}]}} ")
                .unwrap();
        assert_eq!(records.len(), 2);
        assert_eq!(records[0].key.as_deref(), Some("z"));
        assert_eq!(records[1].key.as_deref(), Some("a"));
        assert_eq!(records[1].line, 3);
        assert_eq!(records[1].raw, "{\"array\":[{\"x\":1}]}");
    }

    #[test]
    fn csv_record_locations_respect_quoted_newlines_and_escaped_quotes() {
        let records = csv_records("head,text\r\n1,\"a\n\"\"b\"\r\n2,c\n");
        assert_eq!(records.len(), 3);
        assert_eq!(records[1], (2, "1,\"a\n\"\"b\""));
        assert_eq!(records[2], (4, "2,c"));
    }
}
