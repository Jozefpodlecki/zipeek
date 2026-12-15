use crate::{
    database::{DbError, GeneratorDatabase},
    decompositions::{self, DecompositionImportError},
    grammar::{self, GrammarImportError},
    lexical::{self, CompiledDictionary, IngestionSummary, LexicalImportError},
    reference_data::{self, ReferenceDataError},
    schema::create_schema,
    strokes::{self, StrokeImportError},
    unicode::{self, UnicodeImportError},
    world::{self, WorldImportError},
};
use std::{path::Path, time::Instant};
use thiserror::Error;
use zipeek_assets::inputs::{InputError, VerifiedInputs, verify};
use zipeek_data_protocol::ReviewStatus;

#[derive(Debug, Error)]
pub enum GeneratorError {
    #[error(transparent)]
    Strokes(#[from] StrokeImportError),
    #[error(transparent)]
    Decompositions(#[from] DecompositionImportError),
    #[error(transparent)]
    Inputs(#[from] InputError),
    #[error(transparent)]
    Database(#[from] DbError),
    #[error(transparent)]
    Lexical(#[from] LexicalImportError),
    #[error(transparent)]
    Unicode(#[from] UnicodeImportError),
    #[error(transparent)]
    Grammar(#[from] GrammarImportError),
    #[error(transparent)]
    ReferenceData(#[from] ReferenceDataError),
    #[error(transparent)]
    World(#[from] WorldImportError),
}

#[derive(Debug)]
pub struct PreparedGeneration {
    inputs: VerifiedInputs,
    database: GeneratorDatabase,
}

impl PreparedGeneration {
    pub fn inputs(&self) -> &VerifiedInputs {
        &self.inputs
    }
    pub fn database(&self) -> &GeneratorDatabase {
        &self.database
    }
}

#[derive(Debug)]
pub struct GenerationSummary {
    pub ingestion: IngestionSummary,
    pub entries: usize,
    pub senses: usize,
    pub pending: usize,
    pub dictionary_sha256: String,
    pub dictionary_size_bytes: usize,
}

pub fn prepare(manifest_path: &Path) -> Result<PreparedGeneration, GeneratorError> {
    let inputs = verify(manifest_path)?;
    let database = GeneratorDatabase::open()?;
    create_schema(database.connection())?;
    Ok(PreparedGeneration { inputs, database })
}

pub async fn import_primary(
    prepared: &PreparedGeneration,
    dictionary_path: &Path,
) -> Result<GenerationSummary, GeneratorError> {
    let mut compiled = CompiledDictionary::read(dictionary_path)?;
    let authored: Vec<_> = compiled
        .dictionary
        .entries
        .iter()
        .map(|entry| entry.id.get())
        .collect();
    let connection = prepared.database.connection();
    let inputs = &prepared.inputs;
    let reference_data = reference_data::import_reference_data(connection, inputs)?;
    tracing::info!(?reference_data, "Dictionary reference data imported");
    let grammar = grammar::import_grammar(connection, inputs)?;
    tracing::info!(?grammar, "Grammar catalogue imported");
    let (records, summary) = lexical::ingest(&mut compiled, inputs)?;
    tracing::info!(?summary, "Comprehensive source reconciliation complete");
    let started = Instant::now();
    tracing::info!(
        entries = compiled.dictionary.entries.len(),
        raw_records = records.len(),
        authored_entries = authored.len(),
        "Reconciled lexical database import started"
    );
    lexical::import_reconciled(connection, &compiled, inputs, &records, &authored)?;
    tracing::info!(
        elapsed_ms = started.elapsed().as_millis() as u64,
        "Reconciled lexical database import completed"
    );
    tracing::info!("Unicode catalogue import started");
    unicode::import_unicode(connection, inputs).await?;
    tracing::info!("Hanzi Writer geometry import started");
    let strokes = strokes::import_strokes(connection, inputs)?;
    tracing::info!(strokes, "Hanzi Writer geometry imported");
    tracing::info!("CJK decomposition import started");
    let decompositions =
        decompositions::import_decompositions(connection, inputs, &compiled.dictionary.entries)?;
    tracing::info!(
        ?decompositions,
        "CJK Decomposition corpus and spatial layouts imported"
    );
    tracing::info!("Material difficulty import started");
    lexical::import_difficulty(connection, &compiled.dictionary)?;
    tracing::info!("World and material inventory import started");
    let started = Instant::now();
    world::import_world(connection, inputs)?;
    reference_data::refresh_linguistic_coverage(connection)?;
    tracing::info!(
        elapsed_ms = started.elapsed().as_millis() as u64,
        "World and material inventory import completed"
    );
    Ok(GenerationSummary {
        ingestion: summary,
        entries: compiled.dictionary.entries.len(),
        senses: compiled
            .dictionary
            .entries
            .iter()
            .map(|entry| entry.senses.len())
            .sum(),
        pending: compiled
            .dictionary
            .entries
            .iter()
            .filter(|entry| entry.review_status == ReviewStatus::Pending)
            .count(),
        dictionary_sha256: compiled.sha256,
        dictionary_size_bytes: compiled.size_bytes,
    })
}
