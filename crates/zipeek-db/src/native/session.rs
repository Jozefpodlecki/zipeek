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
    #[error("Required exercise definition is missing: {0}")]
    MissingExerciseDefinition(String),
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

    pub fn execute_batch(&self, resource: &str, sql: &str) -> Result<(), StatementError> {
        let statements = self.0.parse(sql).map_err(|source| StatementError {
            query: resource.to_owned(),
            source,
        })?;
        for (index, statement) in statements.enumerate() {
            let statement_error = |source| StatementError {
                query: format!("{resource}, statement {}", index + 1),
                source,
            };
            let statement = statement.map_err(&statement_error)?;
            self.0
                .execute(statement, Parameters::None)
                .map_err(statement_error)?;
        }
        Ok(())
    }

    pub fn bulk_sql(prefix: &str, columns: usize, rows: usize) -> String {
        let mut sql = String::from(prefix);
        sql.push_str(" VALUES ");
        for row in 0..rows {
            if row != 0 {
                sql.push(',');
            }
            sql.push('(');
            for column in 0..columns {
                if column != 0 {
                    sql.push(',');
                }
                sql.push('$');
                sql.push_str(&(row * columns + column + 1).to_string());
            }
            sql.push(')');
        }
        sql
    }

    pub fn execute_insert(
        &self,
        prefix: &str,
        columns: usize,
        rows: usize,
        suffix: &str,
        parameters: QueryParameters<'_>,
    ) -> Result<(), StatementError> {
        let mut sql = Self::bulk_sql(prefix, columns, rows);
        sql.push_str(suffix);
        self.0
            .execute(&sql, parameters.into_driver())
            .map_err(|source| {
                tracing::error!(operation = prefix.trim(), rows, columns, %source, "Bulk insert failed");
                StatementError {
                    query: format!("{} ({rows} rows, {columns} columns)", prefix.trim()),
                    source,
                }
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
    use serde_json::{Value, json};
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
    fn batches_accept_multiline_values_comments_and_quoted_semicolons()
    -> Result<(), Box<dyn StdError>> {
        let database = GeneratorDatabase::open()?;
        let session = database.session();
        session.execute_batch(
            "test_seed.sql",
            "-- Seed with a blank line.

CREATE TABLE batch_test (id INTEGER, name VARCHAR);

INSERT INTO batch_test (id, name) VALUES
    (1, 'a;b'),
    (2, 'it''s fine');
/* trailing comment */",
        )?;
        let rows: Vec<TestRow> = session.read_rows(
            "SELECT id, name FROM batch_test ORDER BY id",
            QueryParameters::EMPTY,
            None,
        )?;
        assert_eq!(rows, vec![
            TestRow { id: 1, name: "a;b".into() },
            TestRow { id: 2, name: "it's fine".into() },
        ]);
        Ok(())
    }

    #[test]
    fn batches_report_failure_and_do_not_manage_transactions() -> Result<(), Box<dyn StdError>> {
        let database = GeneratorDatabase::open()?;
        let session = database.session();
        let error = session.execute_batch(
            "broken_seed.sql",
            "CREATE TABLE batch_test (id INTEGER, name VARCHAR);
INSERT INTO batch_test VALUES (1, 'kept');
INSERT INTO missing_batch_table VALUES (2);
INSERT INTO batch_test VALUES (3, 'not reached');",
        ).unwrap_err();
        assert!(error.to_string().contains("broken_seed.sql, statement 3"));
        let rows: Vec<TestRow> = session.read_rows(
            "SELECT id, name FROM batch_test",
            QueryParameters::EMPTY,
            None,
        )?;
        assert_eq!(rows, vec![TestRow { id: 1, name: "kept".into() }]);
        assert!(session.execute_batch("invalid.sql", "SELECT FROM;").is_err());
        assert!(session.execute("").is_err());
        Ok(())
    }

    #[test]
    fn one_shot_conflict_insert_preserves_existing_rows_and_nullable_values()
    -> Result<(), Box<dyn StdError>> {
        let database = GeneratorDatabase::open()?;
        let session = database.session();
        session.execute("CREATE TABLE bulk_fixture (id INTEGER PRIMARY KEY, label VARCHAR)")?;
        session.execute("INSERT INTO bulk_fixture VALUES (1, 'original')")?;
        let missing: Option<String> = None;
        session.execute_insert(
            "INSERT INTO bulk_fixture (id, label)",
            2,
            2,
            " ON CONFLICT DO NOTHING",
            QueryParameters::new(&[&1_i32, &"replacement", &2_i32, &missing]),
        )?;
        let rows = session.read_rows::<Value>(
            "SELECT id, label FROM bulk_fixture ORDER BY id",
            QueryParameters::EMPTY,
            None,
        )?;
        assert_eq!(
            rows,
            vec![
                json!({"id": 1, "label": "original"}),
                json!({"id": 2, "label": null}),
            ]
        );
        Ok(())
    }

    #[test]
    fn full_batch_has_unique_sequential_parameters() {
        let rows = 2_048;
        let sql = DatabaseSession::bulk_sql("INSERT INTO t", 10, rows);
        let parameters: Vec<usize> = sql
            .split(|c: char| !c.is_ascii_digit())
            .filter(|value| !value.is_empty())
            .map(|value| value.parse().unwrap())
            .collect();
        assert_eq!(parameters, (1..=10 * rows).collect::<Vec<_>>());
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
