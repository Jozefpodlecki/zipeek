use super::{CompiledDictionary, LexicalImportError};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};
use zipeek_assets::{inputs::VerifiedInputs, sha256_hex};
use zipeek_core::cedict::{Record, normalize_pronunciation, parse};
use zipeek_data_protocol::{Dictionary, LexicalEntry, SourceKind, SourceReference};
use zipeek_db::native::{Connection, Parameters, QueryParameter};

#[derive(Default, Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IngestionSummary {
    pub source_records: usize,
    pub independent_entries: usize,
    pub merged_identities: usize,
    pub resolved_variants: usize,
    pub resolved_abbreviations: usize,
    pub unresolved_references: usize,
    pub ambiguous_matches: usize,
    pub invalid_records: usize,
    pub hsk_records: usize,
    pub hsk_matched: usize,
    pub hsk_created: usize,
    pub hsk_ambiguous: usize,
    pub idiom_records: usize,
    pub idiom_matched: usize,
    pub idiom_created: usize,
    pub proverb_records: usize,
    pub proverb_matched: usize,
    pub proverb_created: usize,
    pub supplementary_unresolved: usize,
}

pub struct RawRecord {
    pub snapshot: u32,
    pub ordinal: u32,
    pub line: u32,
    pub text: String,
    pub status: String,
    pub entry: Option<u32>,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Ledger {
    entries: BTreeMap<String, u32>,
    senses: BTreeMap<String, u32>,
}

fn failure(detail: impl Into<String>) -> LexicalImportError {
    LexicalImportError::Source(detail.into())
}

fn read(path: &Path) -> Result<Vec<u8>, LexicalImportError> {
    fs::read(path).map_err(|source| LexicalImportError::Read {
        path: path.to_owned(),
        source,
    })
}

pub(super) fn identity(simplified: &str, traditional: &str, pinyin: &str) -> String {
    format!(
        "{simplified}\t{traditional}\t{}",
        normalize_pronunciation(pinyin)
    )
}

pub(super) fn allocate(
    map: &mut BTreeMap<String, u32>,
    key: String,
    high: &mut u32,
) -> Result<u32, LexicalImportError> {
    if let Some(id) = map.get(&key) {
        return Ok(*id);
    }
    *high = high
        .checked_add(1)
        .filter(|id| *id <= i32::MAX as u32)
        .ok_or(LexicalImportError::IntegerRange)?;
    map.insert(key, *high);
    Ok(*high)
}

pub(super) fn reference(gloss: &str) -> Option<(&str, bool)> {
    for (prefix, abbreviation) in [
        ("old variant of ", false),
        ("variant of ", false),
        ("also written ", false),
        ("abbr. for ", true),
        ("abbr. of ", true),
        ("abbreviation of ", true),
        ("abbreviation for ", true),
        ("abbr for ", true),
        ("abbr of ", true),
    ] {
        if let Some(target) = gloss.strip_prefix(prefix) {
            return Some((target, abbreviation));
        }
    }
    None
}

fn independent(record: &Record) -> Vec<&str> {
    record
        .glosses
        .iter()
        .map(String::as_str)
        .filter(|gloss| reference(gloss).is_none() && !gloss.starts_with("CL:"))
        .collect()
}

pub(super) fn source(snapshot: u32, record: u32) -> Result<SourceReference, LexicalImportError> {
    serde_json::from_value(serde_json::json!({"snapshot_id":snapshot,"record_id":record}))
        .map_err(Into::into)
}

pub(super) fn entry(
    record: &Record,
    id: u32,
    senses: Vec<serde_json::Value>,
    sources: &[SourceReference],
) -> Result<LexicalEntry, LexicalImportError> {
    serde_json::from_value(serde_json::json!({
        "id":id,"simplified":record.simplified,"traditional":record.traditional,
        "pinyin":record.pronunciation,"kind":"word","review_status":"pending",
        "senses":senses,"sources":sources
    }))
    .map_err(Into::into)
}

pub(crate) fn ingest(
    compiled: &mut CompiledDictionary,
    inputs: &VerifiedInputs,
) -> Result<(Vec<RawRecord>, IngestionSummary), LexicalImportError> {
    let root = inputs
        .source("vocabulary-categories")
        .ok_or(LexicalImportError::Catalogue("vocabulary-categories"))?
        .file()
        .path()
        .parent()
        .ok_or_else(|| failure("missing source root"))?;
    let dictionary = &mut compiled.dictionary;
    let Some(snapshot) = dictionary
        .source_snapshots
        .iter_mut()
        .find(|snapshot| snapshot.kind == SourceKind::CcCedict)
    else {
        return Err(failure("missing CC-CEDICT snapshot"));
    };
    let snapshot_id = snapshot.id.get();
    let path = root.join(&snapshot.filename);
    let bytes = read(&path)?;
    if sha256_hex(&bytes) != snapshot.sha256 {
        return Err(failure(
            "CC-CEDICT source fingerprint does not match canonical snapshot",
        ));
    }
    let text = std::str::from_utf8(&bytes).map_err(|error| failure(error.to_string()))?;
    let mut raw = Vec::new();
    let mut parsed = Vec::new();
    let mut summary = IngestionSummary::default();
    for (line, text) in text.lines().enumerate() {
        if text.trim().is_empty() || text.trim_start().starts_with('#') {
            continue;
        }
        let ordinal = u32::try_from(raw.len() + 1).map_err(|_| LexicalImportError::IntegerRange)?;
        let record = parse(text);
        if record.is_err() {
            summary.invalid_records += 1;
        }
        raw.push(RawRecord {
            snapshot: snapshot_id,
            ordinal,
            line: u32::try_from(line + 1).map_err(|_| LexicalImportError::IntegerRange)?,
            text: text.to_owned(),
            status: if record.is_ok() {
                "unresolved"
            } else {
                "invalid"
            }
            .into(),
            entry: None,
        });
        parsed.push(record.ok());
    }
    if raw.len() != snapshot.record_count as usize {
        return Err(failure(
            "CC-CEDICT record count differs from source snapshot",
        ));
    }
    summary.source_records = raw.len();
    let ledger_path = root.join("lexical-identities.json");
    let lock_path = root.join("lexical-identities.lock");
    let lock = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(&lock_path)
        .map_err(|source| LexicalImportError::Read {
            path: lock_path,
            source,
        })?;
    lock.try_lock()
        .map_err(|error| failure(format!("identity ledger is locked: {error}")))?;
    let mut ledger: Ledger = match fs::read(&ledger_path) {
        Ok(bytes) => serde_json::from_slice(&bytes)?,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ledger::default(),
        Err(source) => {
            return Err(LexicalImportError::Read {
                path: ledger_path,
                source,
            });
        }
    };
    for (kind, values, reserved) in [
        ("entry", &ledger.entries, dictionary.entry_id_high_water),
        ("sense", &ledger.senses, dictionary.sense_id_high_water),
    ] {
        let ids: BTreeSet<_> = values.values().copied().collect();
        if ids.len() != values.len()
            || ids
                .iter()
                .any(|id| *id <= reserved || *id > i32::MAX as u32)
        {
            return Err(failure(format!("invalid {kind} identity ledger")));
        }
    }
    let mut entry_high = ledger
        .entries
        .values()
        .copied()
        .max()
        .unwrap_or(0)
        .max(dictionary.entry_id_high_water);
    let mut sense_high = ledger
        .senses
        .values()
        .copied()
        .max()
        .unwrap_or(0)
        .max(dictionary.sense_id_high_water);
    let canonical_count = dictionary.entries.len();
    let mut identities: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (index, entry) in dictionary.entries.iter().enumerate() {
        identities
            .entry(identity(
                &entry.simplified,
                &entry.traditional,
                &entry.pinyin,
            ))
            .or_default()
            .push(index);
    }
    let occupied_entries: BTreeSet<_> = dictionary
        .entries
        .iter()
        .map(|entry| entry.id.get())
        .chain(dictionary.retired_entry_ids.iter().map(|id| id.get()))
        .collect();
    let occupied_senses: BTreeSet<_> = dictionary
        .entries
        .iter()
        .flat_map(|entry| entry.senses.iter().map(|sense| sense.id.get()))
        .chain(dictionary.retired_sense_ids.iter().map(|id| id.get()))
        .collect();
    if ledger
        .entries
        .values()
        .any(|id| occupied_entries.contains(id))
        || ledger
            .senses
            .values()
            .any(|id| occupied_senses.contains(id))
    {
        return Err(failure(
            "import identity ledger collides with authored or retired identities",
        ));
    }
    for (index, record) in parsed.iter().enumerate() {
        let Some(record) = record else {
            continue;
        };
        let meanings = independent(record);
        if meanings.is_empty() {
            continue;
        }
        let key = identity(&record.simplified, &record.traditional, &record.normalized);
        let evidence = source(snapshot_id, raw[index].ordinal)?;
        if let Some(candidates) = identities.get(&key) {
            if candidates.len() != 1 {
                raw[index].status = "ambiguous".into();
                summary.ambiguous_matches += 1;
                continue;
            }
            let owner = candidates[0];
            let existing = &mut dictionary.entries[owner];
            if !existing.sources.contains(&evidence) {
                existing.sources.push(evidence.clone());
            }
            raw[index].entry = Some(existing.id.get());
            raw[index].status = "merged".into();
            summary.merged_identities += 1;
            if owner < canonical_count {
                continue;
            }
        }
        let id = allocate(&mut ledger.entries, key.clone(), &mut entry_high)?;
        let mut senses = Vec::new();
        let mut seen = BTreeSet::new();
        for gloss in meanings {
            if !seen.insert(gloss) {
                continue;
            }
            let sense_key = format!("{key}\t{gloss}");
            let sense_id = allocate(&mut ledger.senses, sense_key, &mut sense_high)?;
            senses.push(serde_json::json!({"id":sense_id,"glosses":gloss.split(';').map(str::trim).filter(|text| !text.is_empty()).collect::<Vec<_>>(),"sources":[evidence.clone()]}));
        }
        if let Some(candidates) = identities.get(&key) {
            let existing = &mut dictionary.entries[candidates[0]];
            for value in senses {
                let sense: zipeek_data_protocol::LexicalSense = serde_json::from_value(value)?;
                if !existing
                    .senses
                    .iter()
                    .any(|existing| existing.id == sense.id)
                {
                    existing.senses.push(sense);
                }
            }
        } else {
            identities.insert(key, vec![dictionary.entries.len()]);
            dictionary
                .entries
                .push(entry(record, id, senses, &[evidence])?);
            summary.independent_entries += 1;
        }
        raw[index].entry = Some(id);
        raw[index].status = "imported".into();
    }
    resolve_references(dictionary, &parsed, &mut raw, &mut summary)?;
    super::supplementary::reconcile(
        dictionary,
        root,
        super::supplementary::Allocation {
            entries: &mut ledger.entries,
            senses: &mut ledger.senses,
            entry_high: &mut entry_high,
            sense_high: &mut sense_high,
        },
        &mut raw,
        &mut summary,
    )?;
    dictionary.entry_id_high_water = entry_high;
    dictionary.sense_id_high_water = sense_high;
    let bytes = serde_json::to_vec(&ledger)?;
    if fs::read(&ledger_path).ok().as_deref() != Some(bytes.as_slice()) {
        let temporary = ledger_path.with_extension("json.new");
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary)
            .map_err(|source| LexicalImportError::Read {
                path: temporary.clone(),
                source,
            })?;
        use std::io::Write;
        file.write_all(&bytes)
            .and_then(|()| file.sync_all())
            .map_err(|source| LexicalImportError::Read {
                path: temporary.clone(),
                source,
            })?;
        drop(file);
        fs::rename(&temporary, &ledger_path).map_err(|source| LexicalImportError::Read {
            path: ledger_path.clone(),
            source,
        })?;
    }
    tracing::info!(summary = %serde_json::to_string(&summary)?, "Deterministic lexical ingestion");
    Ok((raw, summary))
}

fn resolve_references(
    dictionary: &mut Dictionary,
    parsed: &[Option<Record>],
    raw: &mut [RawRecord],
    summary: &mut IngestionSummary,
) -> Result<(), LexicalImportError> {
    let mut forms: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (index, record) in parsed.iter().enumerate() {
        if let Some(record) = record {
            for form in [&record.simplified, &record.traditional] {
                let candidates = forms.entry(form.clone()).or_default();
                if !candidates.contains(&index) {
                    candidates.push(index);
                }
            }
        }
    }
    for _ in 0..32 {
        let mut changed = false;
        for index in 0..raw.len() {
            if raw[index].entry.is_some() || parsed[index].is_none() {
                continue;
            }
            let record = parsed[index]
                .as_ref()
                .ok_or_else(|| failure("missing parsed record"))?;
            let references: Vec<_> = record
                .glosses
                .iter()
                .filter_map(|gloss| reference(gloss))
                .collect();
            if references.len() != record.glosses.len() {
                continue;
            }
            let mut owners = BTreeSet::new();
            let mut complete = true;
            for (target, _) in &references {
                let (written, reading) =
                    target
                        .split_once('[')
                        .map_or((*target, None), |(written, rest)| {
                            (
                                written,
                                rest.split_once(']').map(|(reading, _)| {
                                    normalize_pronunciation(reading.trim_matches('['))
                                }),
                            )
                        });
                let written = written.trim().rsplit('|').next().unwrap_or_default();
                let matches: BTreeSet<_> = forms
                    .get(written)
                    .into_iter()
                    .flatten()
                    .filter(|candidate| **candidate != index)
                    .filter(|candidate| {
                        reading.as_ref().is_none_or(|reading| {
                            parsed[**candidate]
                                .as_ref()
                                .is_some_and(|record| record.normalized == *reading)
                        })
                    })
                    .filter_map(|candidate| raw[*candidate].entry)
                    .collect();
                if matches.len() != 1 {
                    complete = false;
                    if matches.len() > 1 {
                        raw[index].status = "ambiguous".into();
                    }
                }
                owners.extend(matches);
            }
            if complete && owners.len() == 1 {
                let id = *owners
                    .first()
                    .ok_or_else(|| failure("missing reference owner"))?;
                let owner = dictionary
                    .entries
                    .iter_mut()
                    .find(|entry| entry.id.get() == id)
                    .ok_or_else(|| failure("reference owner missing"))?;
                let abbreviation = references.iter().any(|(_, abbreviation)| *abbreviation);
                if abbreviation && owner.senses.len() != 1 {
                    raw[index].status = "ambiguous".into();
                    continue;
                }
                let evidence = source(raw[index].snapshot, raw[index].ordinal)?;
                if !owner.forms.iter().any(|form| {
                    form.simplified == record.simplified
                        && form.traditional == record.traditional
                        && normalize_pronunciation(&form.pinyin) == record.normalized
                }) {
                    owner.forms.push(serde_json::from_value(serde_json::json!({"kind":if abbreviation {"abbreviation"} else {"variant"},"simplified":record.simplified,"traditional":record.traditional,"pinyin":record.pronunciation,"sources":[evidence]}))?);
                }
                raw[index].entry = Some(id);
                raw[index].status = if abbreviation {
                    summary.resolved_abbreviations += 1;
                    "abbreviation"
                } else {
                    summary.resolved_variants += 1;
                    "variant"
                }
                .into();
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    summary.unresolved_references = raw
        .iter()
        .filter(|record| record.entry.is_none() && record.status != "invalid")
        .count();
    summary.ambiguous_matches = raw
        .iter()
        .filter(|record| record.status == "ambiguous")
        .count();
    Ok(())
}

pub(super) fn insert_raw(
    connection: &Connection,
    records: &[RawRecord],
) -> Result<(), LexicalImportError> {
    for chunk in records.chunks(256) {
        let hashes: Vec<_> = chunk
            .iter()
            .map(|record| sha256_hex(record.text.as_bytes()))
            .collect();
        let mut parameters: Vec<&dyn QueryParameter> = Vec::with_capacity(chunk.len() * 5);
        for (record, hash) in chunk.iter().zip(&hashes) {
            parameters.extend([
                &record.snapshot as &dyn QueryParameter,
                &record.ordinal,
                &record.line,
                &record.text,
                hash,
            ]);
        }
        let sql = crate::bulk::bulk_sql(
            "INSERT INTO lexical_raw_records (snapshot_id, record_id, source_line_number, raw_content, content_sha256)",
            5,
            chunk.len(),
        );
        connection
            .prepare(&sql, true)?
            .execute(Parameters::Positional(&parameters))?
            .drain()?;
        parameters.clear();
        for record in chunk {
            parameters.extend([
                &record.snapshot as &dyn QueryParameter,
                &record.ordinal,
                &record.status,
                &record.entry,
            ]);
        }
        let sql = crate::bulk::bulk_sql(
            "INSERT INTO lexical_source_resolutions (snapshot_id,record_id,status,entry_id)",
            4,
            chunk.len(),
        );
        connection
            .prepare(&sql, true)?
            .execute(Parameters::Positional(&parameters))?
            .drain()?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(lines: &[&str]) -> (Dictionary, Vec<Option<Record>>, Vec<RawRecord>) {
        let dictionary = serde_json::from_str(include_str!(
            "../../../zipeek-data-compiler/data/metadata.json"
        ))
        .unwrap();
        let parsed: Vec<_> = lines
            .iter()
            .map(|line| Some(parse(line).unwrap()))
            .collect();
        let raw = lines
            .iter()
            .enumerate()
            .map(|(index, line)| RawRecord {
                snapshot: 1,
                ordinal: index as u32 + 1,
                line: index as u32 + 30,
                text: (*line).into(),
                status: "unresolved".into(),
                entry: None,
            })
            .collect();
        (dictionary, parsed, raw)
    }

    #[test]
    fn references_follow_chains_and_keep_cycles_unresolved() {
        let (mut dictionary, parsed, mut raw) = fixture(&[
            "甲 甲 [jia3] /variant of 乙[yi3]/",
            "乙 乙 [yi3] /variant of 丙[bing3]/",
            "丙 丙 [bing3] /third/",
            "丁 丁 [ding1] /variant of 戊[wu4]/",
            "戊 戊 [wu4] /variant of 丁[ding1]/",
        ]);
        dictionary
            .entries
            .push(entry(parsed[2].as_ref().unwrap(), 1, vec![], &[]).unwrap());
        raw[2].entry = Some(1);
        let mut summary = IngestionSummary::default();
        resolve_references(&mut dictionary, &parsed, &mut raw, &mut summary).unwrap();
        assert_eq!(raw[0].entry, Some(1));
        assert_eq!(raw[1].entry, Some(1));
        assert!(raw[3].entry.is_none());
        assert!(raw[4].entry.is_none());
        assert_eq!(dictionary.entries[0].forms.len(), 2);
        assert_eq!(summary.unresolved_references, 2);
    }

    #[test]
    fn mixed_references_keep_meanings_and_ambiguous_targets_remain_raw() {
        let record = parse("甲 甲 [[jia3]] /first/variant of 乙[yi3]/").unwrap();
        assert_eq!(independent(&record), ["first"]);
        let (mut dictionary, parsed, mut raw) = fixture(&[
            "甲 甲 [jia3] /variant of 乙/",
            "乙 乙 [yi3] /second/",
            "乙 乙 [yi4] /other reading/",
        ]);
        for index in 1..=2 {
            dictionary
                .entries
                .push(entry(parsed[index].as_ref().unwrap(), index as u32, vec![], &[]).unwrap());
            raw[index].entry = Some(index as u32);
        }
        resolve_references(
            &mut dictionary,
            &parsed,
            &mut raw,
            &mut IngestionSummary::default(),
        )
        .unwrap();
        assert!(raw[0].entry.is_none());
        assert_eq!(raw[0].status, "ambiguous");
        assert_eq!(raw[0].line, 30);
        assert_eq!(raw[0].ordinal, 1);
    }

    #[test]
    fn pinned_v2_snapshot_parses_without_dropping_records() {
        let text = include_str!("../../data/cedict_ts.u8");
        let records: Vec<_> = text
            .lines()
            .filter(|line| !line.trim().is_empty() && !line.starts_with('#'))
            .collect();
        assert_eq!(records.len(), 125568);
        for (index, line) in records.iter().enumerate() {
            assert!(parse(line).is_ok(), "record {}: {line}", index + 1);
        }
    }

    #[test]
    fn ledger_reuses_ids_and_never_reassigns_reserved_or_removed_identities() {
        let mut ledger = BTreeMap::new();
        let mut high = 1_000_000;
        assert_eq!(
            allocate(&mut ledger, "first".into(), &mut high).unwrap(),
            1_000_001
        );
        assert_eq!(
            allocate(&mut ledger, "first".into(), &mut high).unwrap(),
            1_000_001
        );
        assert_eq!(
            allocate(&mut ledger, "second".into(), &mut high).unwrap(),
            1_000_002
        );
    }
}
