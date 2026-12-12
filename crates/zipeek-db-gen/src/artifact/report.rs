use crate::lexical::IngestionSummary;
use std::iter;
use std::{collections::BTreeSet, fs, path::Path};
use zipeek_assets::policy::REPRODUCIBILITY;
use zipeek_assets::policy::WASM_PACKAGE;

use chrono::Utc;
use serde::{Deserialize, Serialize};

use crate::{GenerationSummary, PreparedGeneration};

use super::{ArtifactError, LogicalSnapshot, files};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileChecksum {
    pub path: String,
    pub size_bytes: usize,
    pub sha256: String,
}

impl FileChecksum {
    fn new(path: String, bytes: &[u8]) -> Self {
        Self {
            path,
            size_bytes: bytes.len(),
            sha256: files::hash(bytes),
        }
    }

    fn from_file(name: String, path: &Path) -> Result<Self, ArtifactError> {
        let (size_bytes, sha256) = files::hash_file(path)?;
        Ok(Self {
            path: name,
            size_bytes,
            sha256,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArtifactReport {
    pub ingestion: IngestionSummary,
    pub stroke_reference_count: usize,
    pub decomposition_record_count: usize,
    pub decomposition_component_count: usize,
    pub build_hanzi_character_count: usize,
    pub proverb_count: usize,
    pub created_on: String,
    pub generator_version: String,
    pub generator_manifest_sha256: String,
    pub engine: String,
    pub storage_compatibility: String,
    pub wasm_package: String,
    pub reproducibility: String,
    pub dictionary_sha256: String,
    pub source_entries: usize,
    pub rejected_entries: usize,
    pub rows: usize,
    pub identity_candidates: usize,
    pub character_occurrences: usize,
    pub character_reading_count: usize,
    pub diagnostics: usize,
    pub logical_sha256: String,
    pub diagnostics_sha256: String,
    pub tables: Vec<String>,
    pub columns: Vec<String>,
    pub constraints: Vec<String>,
    pub indexes: Vec<String>,
    pub inputs: Vec<FileChecksum>,
    pub files: Vec<FileChecksum>,
}

pub(super) struct ArtifactReportOptions<'a> {
    pub directory: &'a Path,
    pub prepared: &'a PreparedGeneration,
    pub imported: &'a GenerationSummary,
    pub snapshot: &'a LogicalSnapshot,
}

impl ArtifactReport {
    pub(super) fn new(options: ArtifactReportOptions<'_>) -> Result<Self, ArtifactError> {
        let ArtifactReportOptions {
            directory,
            prepared,
            imported,
            snapshot,
        } = options;
        let mut checksums = Vec::new();
        checksums.push(FileChecksum::from_file(
            "hanzi.duckdb".to_owned(),
            &directory.join("hanzi.duckdb"),
        )?);
        let diagnostics = serde_json::to_vec_pretty(
            &serde_json::json!({"pending_entries": imported.pending, "ingestion": imported.ingestion}),
        )?;
        for (name, bytes) in [
            ("hanzi.diagnostics.json", diagnostics.as_slice()),
            ("INPUTS.toml", prepared.inputs().manifest_bytes()),
            (
                "ATTRIBUTION.md",
                include_bytes!("../../../../docs/dictionary-data/schema/artifact-attribution.md")
                    .as_slice(),
            ),
        ] {
            files::write(&directory.join(name), bytes)?;
            checksums.push(FileChecksum::new(name.to_owned(), bytes));
        }
        let notices = directory.join("notices");
        fs::create_dir(&notices)
            .map_err(|source| files::io("create notices directory", &notices, source))?;
        let mut seen = BTreeSet::new();
        for notice in prepared.inputs().notices() {
            let name = notice
                .path()
                .file_name()
                .and_then(|value| value.to_str())
                .ok_or_else(|| ArtifactError::InvalidNotice {
                    name: notice.path().display().to_string(),
                })?;
            if !seen.insert(name.to_owned()) {
                return Err(ArtifactError::InvalidNotice {
                    name: name.to_owned(),
                });
            }
            files::write(&notices.join(name), notice.bytes())?;
            checksums.push(FileChecksum::new(format!("notices/{name}"), notice.bytes()));
        }
        let report = Self {
            ingestion: imported.ingestion.clone(),
            stroke_reference_count: snapshot.stroke_references.len(),
            decomposition_record_count: snapshot.character_decompositions.len(),
            decomposition_component_count: snapshot.character_components.len(),
            build_hanzi_character_count: snapshot.hanzi_build_layouts.len(),
            proverb_count: snapshot.proverbs.len(),
            created_on: Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string(),
            generator_version: env!("CARGO_PKG_VERSION").to_owned(),
            generator_manifest_sha256: files::hash(include_bytes!("../../Cargo.toml")),
            engine: prepared.database().engine_version().to_owned(),
            storage_compatibility: prepared.database().storage_version().to_owned(),
            wasm_package: WASM_PACKAGE.to_owned(),
            reproducibility: REPRODUCIBILITY.to_owned(),
            dictionary_sha256: imported.dictionary_sha256.clone(),
            source_entries: imported.entries,
            rejected_entries: 0,
            rows: imported.entries,
            identity_candidates: snapshot.rows.len(),
            character_occurrences: snapshot.word_characters.len(),
            character_reading_count: snapshot.character_readings.len(),
            diagnostics: imported.pending,
            logical_sha256: files::hash(&serde_json::to_vec(snapshot)?),
            diagnostics_sha256: files::hash(&diagnostics),
            tables: snapshot.tables.clone(),
            columns: snapshot.columns.clone(),
            constraints: snapshot.constraints.clone(),
            indexes: snapshot.indexes.clone(),
            inputs: prepared
                .inputs()
                .sources()
                .iter()
                .map(|source| FileChecksum::new(source.name().to_owned(), source.file().bytes()))
                .chain(iter::once(FileChecksum {
                    path: "compiled-dictionary".into(),
                    size_bytes: imported.dictionary_size_bytes,
                    sha256: imported.dictionary_sha256.clone(),
                }))
                .collect(),
            files: checksums,
        };
        files::write(
            &directory.join("hanzi.manifest.json"),
            &serde_json::to_vec_pretty(&report)?,
        )?;
        Ok(report)
    }
}
