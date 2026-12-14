use thiserror::Error;
use zipeek_core::material::MaterialAcquisition;

use super::{Connection, DatabaseSession, Error as DuckDbError, Parameters, QueryParameters, StatementError};
use crate::acquisition::{self, AcquisitionBatchError, AcquisitionOperation};

#[derive(Debug, Error)]
pub enum AcquisitionStorageError {
    #[error(transparent)]
    Database(#[from] DuckDbError),
    #[error(transparent)]
    Statement(#[from] StatementError),
    #[error("Invalid material acquisition identity")]
    InvalidIdentity,
    #[error("Material ownership update was not verified")]
    NotRetained,
    #[error(transparent)]
    Batch(#[from] AcquisitionBatchError),
}

pub struct NativeMaterialAcquisitions<'a>(DatabaseSession<'a>);

impl<'a> NativeMaterialAcquisitions<'a> {
    pub fn new(connection: &'a Connection) -> Self {
        Self(DatabaseSession::new(connection))
    }

    pub fn execute(
        &self,
        operation: AcquisitionOperation,
    ) -> Result<Vec<MaterialAcquisition>, AcquisitionStorageError> {
        operation.validate()?;
        self.0.execute(acquisition::INITIALIZE)?;
        if !operation.requested_sets().is_empty() {
            let mut transaction = self.0.transaction()?;
            for id in operation.requested_sets() {
                transaction.execute_with(operation.mutation_sql(), QueryParameters::new(&[&id.as_str()]))?;
            }
            if !operation.satisfied_by(&self.read()?) {
                return Err(AcquisitionStorageError::NotRetained);
            }
            transaction.commit()?;
        }
        let rows = self.read()?;
        if !operation.satisfied_by(&rows) {
            return Err(AcquisitionStorageError::NotRetained);
        }
        Ok(rows)
    }

    fn read(&self) -> Result<Vec<MaterialAcquisition>, AcquisitionStorageError> {
        let mut result = self.0.connection().query(acquisition::READ, Parameters::None)?;
        let mut rows = Vec::new();
        while let Some(chunk) = result.next_chunk()? {
            let vector = chunk.get_vector_at::<String>(0)?;
            for value in vector.reader()?.iter() {
                let id = value.ok_or(AcquisitionStorageError::InvalidIdentity)?;
                rows.push(MaterialAcquisition {
                    set_id: id
                        .parse()
                        .map_err(|_| AcquisitionStorageError::InvalidIdentity)?,
                });
            }
        }
        Ok(rows)
    }
}

#[cfg(test)]
mod tests {
    use std::env;
    use std::fs;
    use std::time;

    use super::super::GeneratorDatabase;
    use super::super::learning::NativeLearningRepository;
    use std::error::Error as StdError;
    use std::time::SystemTime;

    use super::*;

    #[test]
    fn acquisition_is_idempotent_and_does_not_write_learning_evidence()
    -> Result<(), Box<dyn StdError>> {
        let database = GeneratorDatabase::open()?;
        NativeLearningRepository::new(database.connection()).initialize()?;
        let store = NativeMaterialAcquisitions::new(database.connection());
        assert!(store.execute(AcquisitionOperation::List)?.is_empty());
        let set_id = "shared-material".parse()?;
        let operation = AcquisitionOperation::Acquire { set_id };
        let first = store.execute(operation.clone())?;
        assert_eq!(first.len(), 1);
        assert_eq!(store.execute(operation)?, first);
        assert_eq!(store.execute(AcquisitionOperation::List)?, first);
        let mut result = database.connection().query(
            "SELECT (SELECT count(*) FROM learning_events) + (SELECT count(*) FROM learning_recognition)",
            Parameters::None,
        )?;
        let chunk = result.next_chunk()?.ok_or("Missing evidence count")?;
        assert_eq!(
            chunk
                .get_vector_at::<i64>(0)?
                .reader()?
                .iter()
                .next()
                .flatten()
                .copied(),
            Some(0)
        );
        Ok(())
    }

    #[test]
    fn merge_acquisitions_is_additive_and_idempotent() -> Result<(), Box<dyn StdError>> {
        let database = GeneratorDatabase::open()?;
        let store = NativeMaterialAcquisitions::new(database.connection());
        store.execute(AcquisitionOperation::Acquire {
            set_id: "original".parse()?,
        })?;
        let operation = AcquisitionOperation::Merge {
            set_ids: vec!["grammar".parse()?, "pinyin".parse()?],
        };
        let merged = store.execute(operation.clone())?;
        assert_eq!(merged.len(), 3);
        assert_eq!(store.execute(operation)?, merged);
        assert!(
            store
                .execute(AcquisitionOperation::Merge {
                    set_ids: vec!["duplicate".parse()?, "duplicate".parse()?]
                })
                .is_err()
        );
        assert_eq!(store.execute(AcquisitionOperation::List)?, merged);
        Ok(())
    }

    #[test]
    fn removal_only_releases_the_requested_ownership() -> Result<(), Box<dyn StdError>> {
        let database = GeneratorDatabase::open()?;
        let store = NativeMaterialAcquisitions::new(database.connection());
        store.execute(AcquisitionOperation::Merge {
            set_ids: vec!["keep".parse()?, "remove".parse()?],
        })?;
        let remove = AcquisitionOperation::Remove {
            set_id: "remove".parse()?,
        };
        let rows = store.execute(remove.clone())?;
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].set_id.as_str(), "keep");
        assert_eq!(store.execute(remove)?, rows);
        assert_eq!(store.execute(AcquisitionOperation::List)?, rows);
        assert_eq!(
            store
                .execute(AcquisitionOperation::Acquire {
                    set_id: "remove".parse()?
                })?
                .len(),
            2
        );
        Ok(())
    }

    #[test]
    fn acquisition_survives_checkpoint_detach_and_reopen() -> Result<(), Box<dyn StdError>> {
        let database = GeneratorDatabase::open()?;
        let nonce = SystemTime::now()
            .duration_since(time::UNIX_EPOCH)?
            .as_nanos();
        let path = env::temp_dir().join(format!(
            "zipeek-acquisition-{}-{nonce}.duckdb",
            std::process::id()
        ));
        let escaped = path
            .to_string_lossy()
            .replace('\\', "/")
            .replace('\'', "''");
        let session = DatabaseSession::new(database.connection());
        session.execute(&format!("ATTACH '{escaped}' AS owned"))?;
        session.execute("USE owned")?;
        let operation = AcquisitionOperation::Acquire {
            set_id: "retained-set".parse()?,
        };
        let saved =
            NativeMaterialAcquisitions::new(database.connection()).execute(operation.clone())?;
        session.execute("CHECKPOINT owned")?;
        session.execute("USE memory")?;
        session.execute("DETACH owned")?;
        session.execute(&format!("ATTACH '{escaped}' AS owned"))?;
        session.execute("USE owned")?;
        let store = NativeMaterialAcquisitions::new(database.connection());
        assert_eq!(store.execute(AcquisitionOperation::List)?, saved);
        assert_eq!(store.execute(operation)?, saved);
        session.execute("USE memory")?;
        session.execute("DETACH owned")?;
        fs::remove_file(path)?;
        Ok(())
    }
}
