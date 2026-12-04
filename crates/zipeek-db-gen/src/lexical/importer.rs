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
    let mut transaction = DatabaseSession::new(connection).transaction()?;
    let result = LexicalRepository::new(transaction.connection())
        .insert(dictionary, digest)
        .and_then(|()| transaction.commit().map_err(LexicalImportError::from));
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
