use super::{
    CompiledDictionary, LexicalImportError,
    ingestion::RawRecord,
    repository::{
        LexicalRepository, insert_authored, insert_difficulty as insert_difficulty_rows,
        insert_raw_records,
    },
};
use std::time::Instant;
use zipeek_assets::inputs::VerifiedInputs;
use zipeek_data_protocol::Dictionary;
use zipeek_db::native::{Connection, DatabaseSession};

pub fn import(
    connection: &Connection,
    compiled: &CompiledDictionary,
    inputs: &VerifiedInputs,
) -> Result<(), LexicalImportError> {
    compiled.verify_catalogues(inputs)?;
    insert(connection, &compiled.dictionary, &compiled.sha256)
}

fn insert(
    connection: &Connection,
    dictionary: &Dictionary,
    digest: &str,
) -> Result<(), LexicalImportError> {
    in_transaction(connection, |connection| {
        LexicalRepository::new(connection).insert(dictionary, digest)
    })
}

pub fn import_difficulty(
    connection: &Connection,
    dictionary: &Dictionary,
) -> Result<(), LexicalImportError> {
    if let Some(data) = &dictionary.difficulty {
        in_transaction(connection, |connection| {
            insert_difficulty_rows(connection, data, &dictionary.entries)
        })?;
    }
    Ok(())
}

pub fn import_reconciled(
    connection: &Connection,
    compiled: &CompiledDictionary,
    inputs: &VerifiedInputs,
    records: &[RawRecord],
    authored: &[u32],
) -> Result<(), LexicalImportError> {
    compiled.verify_catalogues(inputs)?;
    in_transaction(connection, |connection| {
        LexicalRepository::new(connection).insert(&compiled.dictionary, &compiled.sha256)?;
        insert_authored(connection, authored)?;
        insert_raw_records(connection, records)
    })
}

fn in_transaction(
    connection: &Connection,
    operation: impl FnOnce(&Connection) -> Result<(), LexicalImportError>,
) -> Result<(), LexicalImportError> {
    let started = Instant::now();
    tracing::info!("Lexical transaction started");
    let mut transaction = DatabaseSession::new(connection).transaction()?;
    let result = operation(transaction.connection()).and_then(|()| {
        tracing::info!("Committing lexical transaction");
        let commit_started = Instant::now();
        transaction.commit()?;
        tracing::info!(
            elapsed_ms = commit_started.elapsed().as_millis() as u64,
            total_elapsed_ms = started.elapsed().as_millis() as u64,
            "Lexical transaction committed"
        );
        Ok(())
    });
    match result {
        Ok(()) => Ok(()),
        Err(original) => match transaction.rollback() {
            Ok(()) => Err(original),
            Err(rollback) => Err(LexicalImportError::Rollback {
                original: Box::new(original),
                rollback,
            }),
        },
    }
}
