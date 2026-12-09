use super::{CompiledDictionary, LexicalImportError, repository::LexicalRepository};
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

/// Called after Unicode and grammar catalogues are populated, so every target
/// (including exact Hanzi forms) is subject to a physical foreign key.
pub fn import_difficulty(
    connection: &Connection,
    dictionary: &Dictionary,
) -> Result<(), LexicalImportError> {
    if let Some(data) = &dictionary.difficulty {
        in_transaction(connection, |connection| {
            super::repository::insert_difficulty(connection, data)
        })?;
    }
    Ok(())
}

pub(crate) fn import_reconciled(
    connection: &Connection,
    compiled: &CompiledDictionary,
    inputs: &VerifiedInputs,
    records: &[super::ingestion::RawRecord],
    authored: &[u32],
) -> Result<(), LexicalImportError> {
    compiled.verify_catalogues(inputs)?;
    in_transaction(connection, |connection| {
        LexicalRepository::new(connection).insert(&compiled.dictionary, &compiled.sha256)?;
        super::repository::insert_authored(connection, authored)?;
        super::repository::insert_raw_records(connection, records)
    })
}

fn in_transaction(
    connection: &Connection,
    operation: impl FnOnce(&Connection) -> Result<(), LexicalImportError>,
) -> Result<(), LexicalImportError> {
    let started = std::time::Instant::now();
    tracing::info!("Lexical transaction started");
    let mut transaction = DatabaseSession::new(connection).transaction()?;
    let result = operation(transaction.connection())
        .and_then(|()| {
            tracing::info!("Committing lexical transaction");
            let commit_started = std::time::Instant::now();
            transaction.commit()?;
            tracing::info!(elapsed_ms = commit_started.elapsed().as_millis() as u64,
                total_elapsed_ms = started.elapsed().as_millis() as u64, "Lexical transaction committed");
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
