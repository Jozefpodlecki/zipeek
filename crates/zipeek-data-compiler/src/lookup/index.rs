use std::iter;
use std::result;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};

use serde_json::Value;
use zipeek_data_protocol::difficulty::DifficultyEntity;
use zipeek_data_protocol::{Dictionary, LexicalEntry, SourceReference};

use crate::{
    digest::sha256_hex,
    editorial,
    error::{CompilerError, Result},
    jsonl::{io_error, json_error},
    sources,
};

use super::records::{SourceRecord, numeric, parse_source};
use super::{Baseline, canonical_digest};

type SourceKey = (u32, u32);

pub struct SourceIndex {
    pub dictionary: Dictionary,
    records: BTreeMap<u32, Vec<SourceRecord>>,
    forms: BTreeMap<String, BTreeSet<SourceKey>>,
    readings: BTreeMap<String, BTreeSet<SourceKey>>,
    curated: BTreeMap<String, BTreeSet<usize>>,
    accounted_cedict: BTreeSet<u32>,
    pub grammar: Vec<Value>,
    pub methodology: BTreeMap<String, Value>,
    pub baseline: Baseline,
    pub catalogue_sha256: BTreeMap<String, String>,
}

pub fn entry_sources(entry: &LexicalEntry) -> impl Iterator<Item = &SourceReference> {
    entry
        .sources
        .iter()
        .chain(entry.forms.iter().flat_map(|form| form.sources.iter()))
        .chain(entry.senses.iter().flat_map(|sense| sense.sources.iter()))
}

fn catalogue_digests(root: &Path) -> Result<BTreeMap<String, String>> {
    let mut result = BTreeMap::new();
    for name in ["categories.csv", "grammar/patterns.csv"] {
        let path = root.join(name);
        let bytes = fs::read(&path).map_err(|error| io_error(&path, error))?;
        result.insert(name.to_owned(), sha256_hex(&bytes));
    }
    Ok(result)
}

impl SourceIndex {
    pub fn load(directory: &Path, root: &Path) -> Result<Self> {
        let canonical_sha256 = canonical_digest(directory)?;
        let dictionary = editorial::load(directory, None)?;
        let catalogue_sha256 = catalogue_digests(root)?;
        sources::verify_catalogues(root, &dictionary)?;
        let mut index = Self {
            dictionary,
            records: BTreeMap::new(),
            forms: BTreeMap::new(),
            readings: BTreeMap::new(),
            curated: BTreeMap::new(),
            accounted_cedict: BTreeSet::new(),
            grammar: Vec::new(),
            methodology: BTreeMap::new(),
            baseline: Baseline {
                canonical_sha256,
                source_sha256: BTreeMap::new(),
            },
            catalogue_sha256,
        };
        for snapshot in &index.dictionary.source_snapshots {
            let path = root.join(snapshot.input_relative_path());
            let bytes = fs::read(&path).map_err(|error| io_error(&path, error))?;
            let id = snapshot.id.get();
            let records = parse_source(snapshot.kind, id, &path, &bytes)?;
            let count = u32::try_from(records.len()).map_err(|_| CompilerError::Input {
                path: path.clone(),
                reason: "too many source records".into(),
            })?;
            if count != snapshot.record_count {
                return Err(CompilerError::RecordCount {
                    path,
                    expected: snapshot.record_count,
                    actual: count,
                });
            }
            index.baseline.source_sha256.insert(id, sha256_hex(&bytes));
            index.records.insert(id, records);
        }
        index.build_indices();
        index.load_grammar(root)?;
        index.load_methodology()?;
        if canonical_digest(directory)? != index.baseline.canonical_sha256
            || catalogue_digests(root)? != index.catalogue_sha256
        {
            return Err(CompilerError::Usage(
                "canonical data or reference catalogues changed while loading the index".into(),
            ));
        }
        Ok(index)
    }

    fn build_indices(&mut self) {
        for rows in self.records.values() {
            for record in rows {
                let key = (record.snapshot_id, record.record_id);
                for form in &record.forms {
                    self.forms.entry(form.clone()).or_default().insert(key);
                }
                for reading in &record.pinyin {
                    self.readings
                        .entry(numeric(reading))
                        .or_default()
                        .insert(key);
                }
            }
        }
        for (position, entry) in self.dictionary.entries.iter().enumerate() {
            for (simplified, traditional) in iter::once((&entry.simplified, &entry.traditional))
                .chain(
                    entry
                        .forms
                        .iter()
                        .map(|form| (&form.simplified, &form.traditional)),
                )
            {
                for name in [simplified, traditional] {
                    self.curated
                        .entry(name.clone())
                        .or_default()
                        .insert(position);
                }
            }
            for source in entry_sources(entry) {
                if source.snapshot_id.get() == 1 {
                    self.accounted_cedict.insert(source.record_id.get());
                }
            }
        }
        for sentence in &self.dictionary.example_sentences {
            for source in &sentence.content.sources {
                if source.snapshot_id.get() == 1 {
                    self.accounted_cedict.insert(source.record_id.get());
                }
            }
        }
        for omission in &self.dictionary.omissions {
            if omission.snapshot_id.get() == 1 {
                self.accounted_cedict.insert(omission.record_id.get());
            }
        }
    }

    fn load_grammar(&mut self, root: &Path) -> Result<()> {
        let path = root.join("grammar/patterns.csv");
        let mut reader = csv::Reader::from_path(&path).map_err(|source| CompilerError::Csv {
            path: path.clone(),
            source,
        })?;
        for row in reader.deserialize::<BTreeMap<String, String>>() {
            let row = row.map_err(|source| CompilerError::Csv {
                path: path.clone(),
                source,
            })?;
            self.grammar
                .push(serde_json::to_value(row).map_err(|error| json_error(&path, error))?);
        }
        self.grammar.sort_by_key(|value| {
            value["id"]
                .as_str()
                .and_then(|id| id.parse::<u32>().ok())
                .unwrap_or(u32::MAX)
        });
        Ok(())
    }

    fn load_methodology(&mut self) -> Result<()> {
        let difficulty = self.dictionary.difficulty.as_ref().ok_or_else(|| {
            CompilerError::Usage("canonical difficulty methodology unavailable".into())
        })?;
        let encode = |value: result::Result<Value, serde_json::Error>| {
            value.map_err(|error| CompilerError::Usage(error.to_string()))
        };
        self.methodology.insert(
            "framework".into(),
            encode(serde_json::to_value(&difficulty.framework))?,
        );
        self.methodology.insert(
            "scale".into(),
            encode(serde_json::to_value(&difficulty.levels))?,
        );
        self.methodology.insert(
            "calibration".into(),
            encode(serde_json::to_value(&difficulty.calibration))?,
        );
        for definition in &difficulty.definitions {
            let name = match definition.entity_type {
                DifficultyEntity::Hanzi => "hanzi",
                DifficultyEntity::Vocabulary => "vocabulary",
                DifficultyEntity::Grammar => "grammar",
            };
            self.methodology
                .insert(name.into(), encode(serde_json::to_value(definition))?);
        }
        Ok(())
    }

    pub fn ensure_current(&self, directory: &Path, root: &Path) -> Result<()> {
        if canonical_digest(directory)? != self.baseline.canonical_sha256 {
            return Err(CompilerError::Usage(
                "canonical data changed during refinement".into(),
            ));
        }
        if catalogue_digests(root)? != self.catalogue_sha256 {
            return Err(CompilerError::Usage(
                "reference catalogues changed during refinement".into(),
            ));
        }
        for snapshot in &self.dictionary.source_snapshots {
            let path = root.join(snapshot.input_relative_path());
            let bytes = fs::read(&path).map_err(|error| io_error(&path, error))?;
            let current = sha256_hex(&bytes);
            if self.baseline.source_sha256.get(&snapshot.id.get()) != Some(&current) {
                return Err(CompilerError::Input {
                    path,
                    reason: "source changed during refinement".into(),
                });
            }
        }
        Ok(())
    }

    pub fn cedict_records(&self) -> &[SourceRecord] {
        self.records.get(&1).map(Vec::as_slice).unwrap_or_default()
    }

    pub fn accounted_cedict(&self) -> &BTreeSet<u32> {
        &self.accounted_cedict
    }

    pub fn record(&self, snapshot: u32, ordinal: u32) -> Option<&SourceRecord> {
        self.records
            .get(&snapshot)?
            .get(ordinal.checked_sub(1)? as usize)
    }

    pub fn find(
        &self,
        query: Option<&str>,
        pinyin: Option<&str>,
        snapshot: Option<u32>,
    ) -> Vec<&SourceRecord> {
        let by_form = query.and_then(|query| self.forms.get(query));
        let by_reading = pinyin.and_then(|pinyin| self.readings.get(&numeric(pinyin)));
        if query.is_some() && by_form.is_none() || pinyin.is_some() && by_reading.is_none() {
            return Vec::new();
        }
        let keys = match (by_form, by_reading) {
            (Some(forms), Some(readings)) => {
                forms.intersection(readings).copied().collect::<Vec<_>>()
            }
            (Some(keys), None) | (None, Some(keys)) => keys.iter().copied().collect(),
            (None, None) => return Vec::new(),
        };
        keys.into_iter()
            .filter(|(id, _)| snapshot.is_none_or(|snapshot| snapshot == *id))
            .filter_map(|(id, ordinal)| self.record(id, ordinal))
            .collect()
    }

    pub fn curated(&self, query: &str) -> Vec<&LexicalEntry> {
        self.curated
            .get(query)
            .into_iter()
            .flatten()
            .map(|position| &self.dictionary.entries[*position])
            .collect()
    }
}
