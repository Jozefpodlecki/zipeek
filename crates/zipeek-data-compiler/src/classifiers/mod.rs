mod csv_io;
mod links;
mod review;
mod source;
mod suggestion;

pub use suggestion::{ClassifierDraftError, suggest};

use std::{
    fs,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use thiserror::Error;
use zipeek_data_protocol::{Dictionary, LexicalEntryId, SenseId, validate_dictionary};

use crate::{
    digest::sha256_hex,
    editorial::{load, write_export},
    error::{CompilerError, Result},
    jsonl::{io_error, publish_new, read_json, write_json},
    lookup::{Baseline, SourceIndex},
    visual,
};

use links::{INDEX_HEADERS, Lexicon, apply, index_rows};
use review::{REVIEW_HEADERS, ReviewIssue, ReviewRow, Reviewed, validate};
use source::{AnnotationError, Catalogue, ClassifierRow, SNAPSHOT_ID, SourceAssociation};

const VERSION: u32 = 1;
const SOURCE_NOTICE: &str = "# CC-CEDICT classifier evidence\n\nDerived from the pinned CC-CEDICT community dictionary published by MDBG, including CEDICT copyright Paul Andrew Denisowski (1997, 1998). Source: https://www.mdbg.net/chinese/dictionary?page=cc-cedict and https://cc-cedict.org/. The extracted evidence is licensed under CC BY-SA 4.0: https://creativecommons.org/licenses/by-sa/4.0/. The original notice and license are retained in crates/zipeek-db-gen/data. Extraction splits CL annotations into individual CSV rows and normalizes numbered Pinyin; the original annotation and gloss are retained. Source assertions are not automatic editorial approval.\n";

#[cfg(test)]
mod tests;
const CLASSIFIER_HEADERS: &[&str] = &["simplified", "traditional", "pinyin", "association_count"];
const ASSOCIATION_HEADERS: &[&str] = &[
    "source_snapshot_id",
    "source_record_id",
    "gloss_index",
    "annotation_index",
    "classifier_index",
    "noun_simplified",
    "noun_traditional",
    "noun_pinyin",
    "classifier_simplified",
    "classifier_traditional",
    "classifier_pinyin",
    "scope",
    "source_gloss",
    "annotation",
];

#[derive(Debug, Error)]
pub enum ClassifierError {
    #[error(transparent)]
    Annotation(#[from] AnnotationError),
    #[error("pinned CC-CEDICT source snapshot is unavailable")]
    MissingSource,
    #[error("unexpected classifier CSV columns in {path:?}")]
    Headers { path: PathBuf },
    #[error("classifier catalogue does not match pinned source extraction at {path:?}")]
    CatalogueMismatch { path: PathBuf },
    #[error("classifier review row {row}: {source}")]
    ReviewRow {
        row: usize,
        #[source]
        source: ReviewIssue,
    },
    #[error(
        "classifier review workspace {path:?} is bound to a different dictionary, source or format; create a new review workspace"
    )]
    BaselineMismatch { path: PathBuf },
    #[error("classifier review digest does not match the current review; expected {expected}")]
    DigestMismatch { expected: String },
    #[error("no accepted classifier relationships; review the CSV before export")]
    NoAcceptedRows,
    #[error(
        "classifier output must be a new directory outside the input dictionary, source and review directories: {path:?}"
    )]
    UnsafeOutput { path: PathBuf },
    #[error("classifier index references missing entry {entry_id:?}")]
    UnknownIndexTarget { entry_id: LexicalEntryId },
    #[error(
        "entry {entry_id:?} has no noun or proper-noun senses eligible for classifier suggestions"
    )]
    NoNounSenses { entry_id: LexicalEntryId },
    #[error(
        "no classifier senses exist in the selected dictionary; acquire them before AI suggestions"
    )]
    NoClassifierSenses,
    #[error(
        "classifier suggestion workspace or immutable draft is inconsistent at {path:?}; retain it for diagnosis"
    )]
    SuggestionCorrupt { path: PathBuf },
    #[error("detached classifier export does not round-trip to the prepared dictionary: {path:?}")]
    ExportMismatch { path: PathBuf },
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct CatalogueManifest {
    version: u32,
    source_snapshot_id: u32,
    source_filename: String,
    source_sha256: String,
    source_record_count: usize,
    annotated_records: usize,
    classifier_count: usize,
    association_count: usize,
    license: String,
    attribution: String,
}

fn catalogue_manifest(index: &SourceIndex, catalogue: &Catalogue) -> Result<CatalogueManifest> {
    let snapshot = index
        .dictionary
        .source_snapshots
        .iter()
        .find(|snapshot| snapshot.id.get() == SNAPSHOT_ID)
        .ok_or(ClassifierError::MissingSource)?;
    let source_sha256 = index
        .baseline
        .source_sha256
        .get(&SNAPSHOT_ID)
        .ok_or(ClassifierError::MissingSource)?;
    Ok(CatalogueManifest {
        version: VERSION,
        source_snapshot_id: SNAPSHOT_ID,
        source_filename: snapshot.filename.clone(),
        source_sha256: source_sha256.clone(),
        source_record_count: index.cedict_records().len(),
        annotated_records: catalogue.annotated_records,
        classifier_count: catalogue.classifiers.len(),
        association_count: catalogue.associations.len(),
        license: snapshot.license.clone(),
        attribution: snapshot.attribution.clone(),
    })
}

fn catalogue(index: &SourceIndex) -> Result<Catalogue> {
    if index.cedict_records().is_empty() {
        return Err(ClassifierError::MissingSource.into());
    }
    Catalogue::build(index.cedict_records())
        .map_err(|source| ClassifierError::Annotation(source).into())
}

fn protect_output(output: &Path, inputs: &[&Path]) -> Result<()> {
    let parent = output
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let resolved = parent
        .canonicalize()
        .map_err(|source| io_error(parent, source))?;
    for input in inputs {
        let input = input
            .canonicalize()
            .map_err(|source| io_error(input, source))?;
        if resolved.starts_with(&input) {
            return Err(ClassifierError::UnsafeOutput {
                path: output.into(),
            }
            .into());
        }
    }
    Ok(())
}

fn new_output<T>(output: &Path, write: impl FnOnce() -> Result<T>) -> Result<T> {
    fs::create_dir(output).map_err(|source| io_error(output, source))?;
    let result = write();
    if result.is_err() {
        if let Err(error) = fs::remove_dir_all(output) {
            tracing::warn!(path = ?output, %error, "Cannot remove incomplete classifier output");
        }
    }
    result
}

pub fn export_sources(
    index: &SourceIndex,
    data: &Path,
    sources: &Path,
    output: &Path,
) -> Result<Value> {
    let catalogue = catalogue(index)?;
    let manifest = catalogue_manifest(index, &catalogue)?;
    protect_output(output, &[data, sources])?;
    index.ensure_current(data, sources)?;
    new_output(output, || {
        csv_io::write(
            &output.join("classifiers.csv"),
            CLASSIFIER_HEADERS,
            &catalogue.classifiers,
        )?;
        csv_io::write(
            &output.join("associations.csv"),
            ASSOCIATION_HEADERS,
            &catalogue.associations,
        )?;
        publish_new(&output.join("NOTICE.md"), SOURCE_NOTICE.as_bytes())?;
        index.ensure_current(data, sources)?;
        write_json(&output.join("metadata.json"), &manifest)
    })?;
    Ok(
        json!({"status":"source_catalogue_exported", "output":output, "catalogue":manifest, "canonical_written":false}),
    )
}

pub fn check_sources(index: &SourceIndex, directory: &Path) -> Result<Value> {
    let catalogue = catalogue(index)?;
    let manifest = catalogue_manifest(index, &catalogue)?;
    let metadata = directory.join("metadata.json");
    let actual: CatalogueManifest = read_json(&metadata)?;

    let raw_source_sha256_matches = manifest.source_sha256 == actual.source_sha256;
    let mut expected = manifest;
    expected.source_sha256.clone_from(&actual.source_sha256);
    if actual != expected
        || actual.source_sha256.len() != 64
        || !actual
            .source_sha256
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
    {
        return Err(ClassifierError::CatalogueMismatch { path: metadata }.into());
    }
    let classifiers = directory.join("classifiers.csv");
    if csv_io::read_file::<ClassifierRow>(&classifiers, CLASSIFIER_HEADERS)?
        != catalogue.classifiers
    {
        return Err(ClassifierError::CatalogueMismatch { path: classifiers }.into());
    }
    let associations = directory.join("associations.csv");
    if csv_io::read_file::<SourceAssociation>(&associations, ASSOCIATION_HEADERS)?
        != catalogue.associations
    {
        return Err(ClassifierError::CatalogueMismatch { path: associations }.into());
    }
    Ok(
        json!({"status":"classifier_catalogue_matches_source", "catalogue":actual, "raw_source_sha256_matches":raw_source_sha256_matches, "canonical_written":false}),
    )
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ReviewManifest {
    version: u32,
    baseline: Baseline,
}

fn write_indices(dictionary: &Dictionary, output: &Path) -> Result<usize> {
    let mut rows = index_rows(dictionary)?;
    rows.sort_by(|left, right| {
        (
            &left.noun_simplified,
            &left.noun_pinyin,
            left.noun_entry_id,
            left.noun_sense_id,
            left.classifier_entry_id,
            left.classifier_sense_id,
        )
            .cmp(&(
                &right.noun_simplified,
                &right.noun_pinyin,
                right.noun_entry_id,
                right.noun_sense_id,
                right.classifier_entry_id,
                right.classifier_sense_id,
            ))
    });
    csv_io::write(&output.join("forward.csv"), INDEX_HEADERS, &rows)?;
    rows.sort_by(|left, right| {
        (
            &left.classifier_simplified,
            &left.classifier_pinyin,
            left.classifier_entry_id,
            left.classifier_sense_id,
            left.noun_entry_id,
            left.noun_sense_id,
        )
            .cmp(&(
                &right.classifier_simplified,
                &right.classifier_pinyin,
                right.classifier_entry_id,
                right.classifier_sense_id,
                right.noun_entry_id,
                right.noun_sense_id,
            ))
    });
    csv_io::write(&output.join("reverse.csv"), INDEX_HEADERS, &rows)?;
    Ok(rows.len())
}

pub fn create_review(
    index: &SourceIndex,
    data: &Path,
    sources: &Path,
    output: &Path,
) -> Result<Value> {
    let catalogue = catalogue(index)?;
    let lexicon = Lexicon::new(&index.dictionary);
    let rows: Vec<_> = catalogue
        .associations
        .iter()
        .map(|row| ReviewRow::from_source(row, &lexicon))
        .collect();
    let resolvable = rows
        .iter()
        .filter(|row| row.noun_sense_id.is_some() && row.classifier_sense_id.is_some())
        .count();
    let missing_noun = rows
        .iter()
        .filter(|row| row.noun_candidates.is_empty())
        .count();
    let missing_classifier = rows
        .iter()
        .filter(|row| row.classifier_candidates.is_empty())
        .count();
    protect_output(output, &[data, sources])?;
    index.ensure_current(data, sources)?;
    let existing_links = new_output(output, || {
        csv_io::write(&output.join("review.csv"), REVIEW_HEADERS, &rows)?;
        publish_new(&output.join("NOTICE.md"), SOURCE_NOTICE.as_bytes())?;
        let count = write_indices(&index.dictionary, output)?;
        index.ensure_current(data, sources)?;
        write_json(
            &output.join("manifest.json"),
            &ReviewManifest {
                version: VERSION,
                baseline: index.baseline.clone(),
            },
        )?;
        Ok(count)
    })?;
    Ok(
        json!({"status":"classifier_review_pending", "output":output, "source_associations":rows.len(),
        "unique_sense_pairs":resolvable, "missing_noun":missing_noun, "missing_classifier":missing_classifier,
        "existing_links":existing_links, "canonical_written":false}),
    )
}

struct PreparedReview {
    manifest: ReviewManifest,
    bytes: Vec<u8>,
    digest: String,
    reviewed: Reviewed,
    dictionary: Dictionary,
    added: usize,
    visual_reassessment: Vec<SenseId>,
}

fn prepare(index: &SourceIndex, directory: &Path) -> Result<PreparedReview> {
    let manifest: ReviewManifest = read_json(&directory.join("manifest.json"))?;
    if manifest.version != VERSION || manifest.baseline != index.baseline {
        return Err(ClassifierError::BaselineMismatch {
            path: directory.into(),
        }
        .into());
    }
    let path = directory.join("review.csv");
    let bytes = fs::read(&path).map_err(|source| io_error(&path, source))?;
    let rows = csv_io::read::<ReviewRow>(&path, REVIEW_HEADERS, &bytes)?;
    let catalogue = catalogue(index)?;
    let lexicon = Lexicon::new(&index.dictionary);
    let reviewed = validate(&rows, &catalogue.associations, &lexicon)?;
    let mut dictionary = index.dictionary.clone();
    let added = apply(&mut dictionary, &reviewed.selections);
    let visual_reassessment = visual::invalidate_changed(&mut dictionary)?;
    validate_dictionary(&dictionary)?;
    let mut digest_input = serde_json::to_vec(&manifest).map_err(CompilerError::Serialization)?;
    digest_input.push(0);
    digest_input.extend_from_slice(&bytes);
    let digest = sha256_hex(&digest_input);
    Ok(PreparedReview {
        manifest,
        bytes,
        digest,
        reviewed,
        dictionary,
        added,
        visual_reassessment,
    })
}

impl PreparedReview {
    fn summary(&self) -> Value {
        json!({"review_sha256":self.digest, "accepted_rows":self.reviewed.accepted,
            "pending_rows":self.reviewed.pending, "rejected_rows":self.reviewed.rejected,
            "distinct_reviewed_links":self.reviewed.selections.len(), "new_links":self.added,
            "visual_reassessment_sense_ids":self.visual_reassessment,
            "canonical_written":false})
    }
}

pub fn validate_review(
    index: &SourceIndex,
    data: &Path,
    sources: &Path,
    directory: &Path,
) -> Result<Value> {
    let prepared = prepare(index, directory)?;
    index.ensure_current(data, sources)?;
    Ok(prepared.summary())
}

pub fn accept_review(
    index: &SourceIndex,
    data: &Path,
    sources: &Path,
    review_directory: &Path,
    output: &Path,
    reviewed_digest: &str,
) -> Result<Value> {
    let prepared = prepare(index, review_directory)?;
    if prepared.digest != reviewed_digest {
        return Err(ClassifierError::DigestMismatch {
            expected: prepared.digest,
        }
        .into());
    }
    if prepared.reviewed.accepted == 0 {
        return Err(ClassifierError::NoAcceptedRows.into());
    }
    protect_output(output, &[data, sources, review_directory])?;
    index.ensure_current(data, sources)?;
    let summary = prepared.summary();
    let mut dictionary = prepared.dictionary;
    dictionary.canonicalize();
    new_output(output, || {
        write_export(dictionary.clone(), output)?;
        let sidecar = output.join("classifiers");
        fs::create_dir(&sidecar).map_err(|source| io_error(&sidecar, source))?;
        publish_new(&sidecar.join("review.csv"), &prepared.bytes)?;
        publish_new(&sidecar.join("NOTICE.md"), SOURCE_NOTICE.as_bytes())?;
        write_json(&sidecar.join("review-manifest.json"), &prepared.manifest)?;
        write_indices(&dictionary, &sidecar)?;
        for (name, destination) in [
            ("identity-review.json", output.join("identity-review.json")),
            (
                "candidate-review.json",
                sidecar.join("prior-candidate-review.json"),
            ),
        ] {
            let original = data.join(name);
            if original
                .try_exists()
                .map_err(|source| io_error(&original, source))?
            {
                let bytes = fs::read(&original).map_err(|source| io_error(&original, source))?;
                publish_new(&destination, &bytes)?;
            }
        }
        if load(output, None)? != dictionary {
            return Err(ClassifierError::ExportMismatch {
                path: output.into(),
            }
            .into());
        }
        index.ensure_current(data, sources)?;
        write_json(
            &sidecar.join("acceptance.json"),
            &json!({"status":"detached_classifier_candidate", "review":summary,
            "active_installation_authorized":false}),
        )
    })?;
    Ok(
        json!({"status":"detached_classifier_candidate", "output":output, "review":summary,
        "active_installation_authorized":false}),
    )
}
