use thiserror::Error;

use super::{Connection, GeneratorDatabase, Parameters, Transaction, TransactionFailure};

#[derive(Debug, Error)]
#[error("dictionary SQL statement {query} failed: {source}")]
pub struct StatementError {
    pub query: String,
    #[source]
    pub source: super::Error,
}

#[derive(Clone, Copy)]
pub struct DatabaseSession<'a>(&'a Connection);

impl<'a> DatabaseSession<'a> {
    pub fn new(connection: &'a Connection) -> Self {
        Self(connection)
    }

    pub fn from_database(database: &'a GeneratorDatabase) -> Self {
        Self::new(database.connection())
    }

    pub fn execute(&self, query: &str) -> Result<(), StatementError> {
        self.0
            .execute(query, Parameters::None)
            .map_err(|source| StatementError {
                query: query.to_owned(),
                source,
            })?;
        Ok(())
    }

    pub fn transaction(self) -> Result<Transaction<'a>, super::Error> {
        Transaction::begin(self)
    }

    pub fn with_transaction<T, E>(
        self,
        operation: impl FnOnce(&Transaction<'a>) -> Result<T, E>,
    ) -> Result<T, TransactionFailure<E>> {
        let mut transaction = self.transaction().map_err(TransactionFailure::Begin)?;
        match operation(&transaction) {
            Ok(value) => match transaction.commit() {
                Ok(()) => Ok(value),
                Err(commit) => match transaction.rollback() {
                    Ok(()) => Err(TransactionFailure::Commit(commit)),
                    Err(rollback) => {
                        Err(TransactionFailure::CommitAndRollback { commit, rollback })
                    }
                },
            },
            Err(operation) => match transaction.rollback() {
                Ok(()) => Err(TransactionFailure::Operation(operation)),
                Err(rollback) => Err(TransactionFailure::OperationAndRollback {
                    operation,
                    rollback,
                }),
            },
        }
    }

    pub fn connection(self) -> &'a Connection {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::native::GeneratorDatabase;
    use std::error::Error as StdError;

    #[test]
    fn errors_preserve_failing_statement() -> Result<(), Box<dyn StdError>> {
        let database = GeneratorDatabase::open()?;
        let session = DatabaseSession::from_database(&database);
        let error = session
            .execute("SELECT * FROM nonexistent_test_table")
            .unwrap_err();
        assert!(error.to_string().contains("nonexistent_test_table"));
        Ok(())
    }
}
