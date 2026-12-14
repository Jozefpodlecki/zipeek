use serde::de::DeserializeOwned;
use thiserror::Error;

use super::{
    Connection, Error as DuckDbError, GeneratorDatabase, Parameters, QueryParameters, Transaction,
    TransactionFailure,
};

#[derive(Debug, Error)]
#[error("database SQL statement {query} failed: {source}")]
pub struct StatementError {
    pub query: String,
    #[source]
    pub source: DuckDbError,
}

#[derive(Debug, Error)]
pub enum RowError {
    #[error(transparent)]
    Statement(#[from] StatementError),
    #[error("Database returned a null JSON row")]
    NullRow,
    #[error("Database row decoding failed: {0}")]
    Json(#[from] serde_json::Error),
    #[error("Database result exceeds {0} rows")]
    Limit(usize),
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
        self.0.execute(query, Parameters::None).map_err(|source| StatementError {
            query: query.to_owned(),
            source,
        })?;
        Ok(())
    }

    pub fn execute_with(
        &self,
        query: &str,
        parameters: QueryParameters<'_>,
    ) -> Result<(), StatementError> {
        if parameters.is_empty() {
            return self.execute(query);
        }
        let run = || -> Result<(), DuckDbError> {
            self.0
                .prepare(query, false)?
                .execute(parameters.into_driver())?
                .drain()?;
            Ok(())
        };
        run().map_err(|source| StatementError {
            query: query.to_owned(),
            source,
        })
    }

    pub fn read_rows<T: DeserializeOwned>(
        &self,
        sql: &str,
        parameters: QueryParameters<'_>,
        limit: Option<usize>,
    ) -> Result<Vec<T>, RowError> {
        let query = format!("SELECT to_json(row_value)::VARCHAR FROM ({sql}) AS row_value");
        let statement_error = |source: DuckDbError| StatementError {
            query: sql.to_owned(),
            source,
        };
        let mut result = self.0.query(&query, parameters.into_driver())
            .map_err(|source| statement_error(source.into()))?;
        let mut rows = Vec::new();
        while let Some(chunk) = result.next_chunk().map_err(|source| statement_error(source.into()))? {
            let vector = chunk.get_vector_at::<String>(0).map_err(|source| statement_error(source.into()))?;
            let reader = vector.reader().map_err(|source| statement_error(source.into()))?;
            for value in reader.iter() {
                if let Some(limit) = limit.filter(|limit| rows.len() >= *limit) {
                    return Err(RowError::Limit(limit));
                }
                rows.push(serde_json::from_str(value.ok_or(RowError::NullRow)?)?);
            }
        }
        Ok(rows)
    }

    pub fn transaction(self) -> Result<Transaction<'a>, DuckDbError> {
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
    use super::{DatabaseSession, QueryParameters, RowError};
    use crate::native::GeneratorDatabase;
    use serde::Deserialize;
    use std::error::Error as StdError;

    #[derive(Debug, Deserialize, PartialEq, Eq)]
    struct TestRow {
        id: i32,
        name: String,
    }

    #[test]
    fn bound_statements_and_typed_rows_preserve_values() -> Result<(), Box<dyn StdError>> {
        let database = GeneratorDatabase::open()?;
        let session = database.session();
        session.execute("CREATE TABLE session_test (id INTEGER, name VARCHAR)")?;
        let name = "a'quoted value";
        session.execute_with("INSERT INTO session_test VALUES (?, ?)", QueryParameters::new(&[&7_i32, &name]))?;
        let rows: Vec<TestRow> = session.read_rows(
            "SELECT id, name FROM session_test WHERE id = ?",
            QueryParameters::new(&[&7_i32]),
            Some(1),
        )?;
        assert_eq!(rows, vec![TestRow { id: 7, name: name.into() }]);
        Ok(())
    }

    #[test]
    fn row_limits_and_invalid_results_are_explicit_errors() -> Result<(), Box<dyn StdError>> {
        let database = GeneratorDatabase::open()?;
        let session = database.session();
        let limit = session.read_rows::<TestRow>(
            "SELECT 1 AS id, 'first' AS name UNION ALL SELECT 2, 'second'",
            QueryParameters::EMPTY,
            Some(1),
        );
        assert!(matches!(limit, Err(RowError::Limit(1))));
        let invalid = session.read_rows::<TestRow>("SELECT 1 AS id, NULL AS name", QueryParameters::EMPTY, None);
        assert!(matches!(invalid, Err(RowError::Json(_))));
        let missing = session.read_rows::<TestRow>("SELECT * FROM missing_session_table", QueryParameters::EMPTY, None);
        assert!(matches!(missing, Err(RowError::Statement(_))));
        Ok(())
    }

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
