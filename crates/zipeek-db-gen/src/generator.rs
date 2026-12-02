use crate::schema::create_schema;

use std::path::Path;

use thiserror::Error;

use crate::{
    database::{DbError, GeneratorDatabase},
    decompositions::{self, DecompositionImportError},
    import::{
        HskImport, ImportError, apply_cedict_fallback, expand_with_cedict, import_relationship_csv,
        insert_full_dictionary, parse_hsk,
    },
    inputs::{InputError, VerifiedInputs, verify},
    proverbs::{ProverbImportError, import_proverbs},
    strokes::{self, StrokeImportError},
    unicode::{self, UnicodeImportError},
};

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
    Import(#[from] ImportError),
    #[error(transparent)]
    Unicode(#[from] UnicodeImportError),
    #[error(transparent)]
    Proverbs(#[from] ProverbImportError),
    #[error(transparent)]
    Grammar(#[from] crate::grammar::GrammarImportError),
    #[error(transparent)]
    ReferenceData(#[from] crate::reference_data::ReferenceDataError),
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

pub fn prepare(manifest_path: &Path) -> Result<PreparedGeneration, GeneratorError> {
    let inputs = verify(manifest_path)?;
    let database = GeneratorDatabase::open()?;
    create_schema(database.connection())?;
    Ok(PreparedGeneration { inputs, database })
}

pub async fn import_primary(prepared: &PreparedGeneration) -> Result<HskImport, GeneratorError> {
    let reference_data = crate::reference_data::import_reference_data(
        prepared.database.connection(),
        &prepared.inputs,
    )?;
    tracing::info!(?reference_data, "Dictionary reference data imported");
    let source = prepared
        .inputs
        .source("hsk-primary")
        .ok_or(ImportError::MissingSource {
            name: "hsk-primary",
        })?;
    let mut imported = parse_hsk(source.file().bytes())?;
    {
        let fallback = prepared
            .inputs
            .source("cc-cedict-fallback")
            .ok_or(ImportError::MissingSource {
                name: "cc-cedict-fallback",
            })?;
        apply_cedict_fallback(&mut imported, fallback.file().bytes())?;
        let expansion = expand_with_cedict(&mut imported, fallback.file().bytes())?;
        imported.character_readings = expansion.character_readings;
        tracing::info!(
            added_words = expansion.added_words,
            "CC-CEDICT vocabulary expanded"
        );
    }
    insert_full_dictionary(
        prepared.database.connection(),
        &imported.words,
        &imported.senses,
        &imported.character_readings,
    )?;
    tracing::info!("Importing word relationships from the bundled CSV");
    import_relationship_csv(prepared.database.connection())?;
    unicode::import_unicode(prepared.database.connection(), &prepared.inputs).await?;
    let strokes = strokes::import_strokes(prepared.database.connection(), &prepared.inputs)?;
    tracing::info!(strokes, "Hanzi Writer geometry imported");
    let decompositions = decompositions::import_decompositions(
        prepared.database.connection(), &prepared.inputs, &imported.words,
    )?;
    tracing::info!(?decompositions, "CJK Decomposition corpus and spatial layouts imported");
    let proverbs = import_proverbs(prepared.database.connection(), &prepared.inputs)?;
    tracing::info!(?proverbs, "Proverbs imported and refined");
    let grammar = crate::grammar::import_grammar(prepared.database.connection(), &prepared.inputs)?;
    tracing::info!(?grammar, "Grammar CSV catalogue imported");
    Ok(imported)
}
