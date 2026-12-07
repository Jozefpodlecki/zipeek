use std::{collections::HashSet, fmt, fs, path::Path};

use serde::{
    Deserialize, Deserializer,
    de::{self, IgnoredAny, MapAccess, SeqAccess, Visitor},
};
use zipeek_data_protocol::{
    CategoryDefinition, CategoryId, Dictionary, GrammarPatternId, SourceKind,
};

use crate::{
    error::{CompilerError, Result},
    jsonl::{io_error, json_error},
};

const EXPECTED_SOURCES: [(SourceKind, &str); 5] = [
    (SourceKind::CcCedict, "cedict_ts.u8"),
    (SourceKind::Proverbs, "chinese_proverbs.csv"),
    (SourceKind::Idioms, "成语及俗语词典.json"),
    (
        SourceKind::HistoricalClassification,
        "classifications/cc-cedict-2026-10-26-classified.json",
    ),
    (SourceKind::Hsk, "hsk-complete-a66fd30.json"),
];

pub(crate) fn check_inventory(dictionary: &Dictionary) -> Result<()> {
    if dictionary.source_snapshots.len() != EXPECTED_SOURCES.len()
        || dictionary.categories.is_empty()
        || !EXPECTED_SOURCES
            .iter()
            .enumerate()
            .all(|(index, (kind, filename))| {
                dictionary.source_snapshots.iter().any(|snapshot| {
                    snapshot.id.get() as usize == index + 1
                        && snapshot.kind == *kind
                        && snapshot.filename == *filename
                })
            })
    {
        return Err(CompilerError::SourceInventory);
    }
    Ok(())
}

fn input_error(path: &Path, reason: impl Into<String>) -> CompilerError {
    CompilerError::Input {
        path: path.to_path_buf(),
        reason: reason.into(),
    }
}

fn csv_error(path: &Path, source: csv::Error) -> CompilerError {
    CompilerError::Csv {
        path: path.to_path_buf(),
        source,
    }
}

fn read_source_bytes(path: &Path) -> Result<Vec<u8>> {
    fs::read(path).map_err(|source| io_error(path, source))
}

struct ArrayCount;

impl<'de> Visitor<'de> for ArrayCount {
    type Value = u32;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a source JSON array")
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut sequence: A) -> std::result::Result<u32, A::Error> {
        let mut count = 0u32;
        while sequence.next_element::<IgnoredAny>()?.is_some() {
            count = count
                .checked_add(1)
                .ok_or_else(|| de::Error::custom("too many source records"))?;
        }
        Ok(count)
    }
}

struct ObjectCount;

impl<'de> Visitor<'de> for ObjectCount {
    type Value = u32;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a source JSON object with unique keys")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> std::result::Result<u32, A::Error> {
        let mut keys = HashSet::new();
        while let Some(key) = map.next_key::<String>()? {
            if !keys.insert(key) {
                return Err(de::Error::custom("duplicate idiom source key"));
            }
            map.next_value::<IgnoredAny>()?;
        }
        u32::try_from(keys.len()).map_err(|_| de::Error::custom("too many source records"))
    }
}

pub(crate) fn count_records(kind: SourceKind, path: &Path, bytes: &[u8]) -> Result<u32> {
    match kind {
        SourceKind::CcCedict => {
            let text =
                std::str::from_utf8(bytes).map_err(|error| input_error(path, error.to_string()))?;
            let count = text
                .lines()
                .map(str::trim)
                .filter(|line| !line.is_empty() && !line.starts_with('#'))
                .count();
            u32::try_from(count).map_err(|_| input_error(path, "too many source records"))
        }
        SourceKind::Proverbs => {
            let mut reader = csv::Reader::from_reader(bytes);
            if !reader
                .headers()
                .map_err(|source| csv_error(path, source))?
                .iter()
                .any(|name| name == "dataset_entry_id")
            {
                return Err(input_error(path, "missing dataset_entry_id header"));
            }
            let mut count = 0u32;
            for record in reader.records() {
                record.map_err(|source| csv_error(path, source))?;
                count = count
                    .checked_add(1)
                    .ok_or_else(|| input_error(path, "too many source records"))?;
            }
            Ok(count)
        }
        SourceKind::Idioms | SourceKind::HistoricalClassification | SourceKind::Hsk => {
            let mut deserializer = serde_json::Deserializer::from_slice(bytes);
            let count = if kind == SourceKind::Idioms {
                (&mut deserializer).deserialize_map(ObjectCount)
            } else {
                (&mut deserializer).deserialize_seq(ArrayCount)
            }
            .map_err(|source| json_error(path, source))?;
            deserializer
                .end()
                .map_err(|source| json_error(path, source))?;
            Ok(count)
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum CategoryStatus {
    Active,
    Retired,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CategoryRow {
    id: u32,
    slug: String,
    label: String,
    parent_id: Option<u32>,
    taxonomy_version: u32,
    status: CategoryStatus,
    description: String,
}

fn verify_categories(root: &Path, dictionary: &Dictionary) -> Result<()> {
    let path = root.join("categories.csv");
    let bytes = read_source_bytes(&path)?;
    let mut reader = csv::Reader::from_reader(bytes.as_slice());
    let mut categories = Vec::new();
    for result in reader.deserialize::<CategoryRow>() {
        let row = result.map_err(|source| csv_error(&path, source))?;
        if row.taxonomy_version != dictionary.taxonomy_version {
            return Err(CompilerError::CatalogueMismatch { path });
        }
        categories.push(CategoryDefinition {
            id: CategoryId::new(row.id)?,
            slug: row.slug,
            label: row.label,
            parent_id: row.parent_id.map(CategoryId::new).transpose()?,
            retired: matches!(row.status, CategoryStatus::Retired),
            description: row.description,
        });
    }
    categories.sort_unstable_by_key(|category| category.id);
    if categories != dictionary.categories {
        return Err(CompilerError::CatalogueMismatch { path });
    }
    Ok(())
}

fn verify_grammar(root: &Path, dictionary: &Dictionary) -> Result<()> {
    let path = root.join("grammar/patterns.csv");
    let bytes = read_source_bytes(&path)?;
    let mut reader = csv::Reader::from_reader(bytes.as_slice());
    let headers = reader
        .headers()
        .map_err(|source| csv_error(&path, source))?;
    if headers.get(0) != Some("id") {
        return Err(input_error(&path, "missing leading grammar id header"));
    }
    let mut ids = Vec::new();
    for result in reader.records() {
        let row = result.map_err(|source| csv_error(&path, source))?;
        let id = row
            .get(0)
            .and_then(|value| value.parse::<u32>().ok())
            .ok_or_else(|| input_error(&path, "invalid grammar id"))?;
        ids.push(GrammarPatternId::new(id));
    }
    ids.sort_unstable();
    if ids != dictionary.grammar_pattern_ids {
        return Err(CompilerError::CatalogueMismatch { path });
    }
    Ok(())
}

pub fn verify_catalogues(root: &Path, dictionary: &Dictionary) -> Result<()> {
    check_inventory(dictionary)?;
    verify_categories(root, dictionary)?;
    verify_grammar(root, dictionary)
}

pub(crate) fn verify_sources(root: &Path, dictionary: &Dictionary) -> Result<()> {
    verify_catalogues(root, dictionary)?;
    for snapshot in &dictionary.source_snapshots {
        let path = root.join(&snapshot.filename);
        let bytes = read_source_bytes(&path)?;
        let actual = count_records(snapshot.kind, &path, &bytes)?;
        if actual != snapshot.record_count {
            return Err(CompilerError::RecordCount {
                path,
                expected: snapshot.record_count,
                actual,
            });
        }
    }
    Ok(())
}
