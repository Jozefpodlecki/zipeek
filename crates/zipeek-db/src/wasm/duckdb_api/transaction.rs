use super::{ConnectionState, DbConnection};
use crate::wasm::error::js_error;
use crate::wasm::DbError;
use wasm_bindgen::JsValue;

pub struct DbTransaction<'a> {
    connection: &'a mut DbConnection,
    completed: bool,
}

pub(super) async fn begin(connection: &mut DbConnection) -> Result<DbTransaction<'_>, DbError> {
    if connection.state.get() != ConnectionState::Ready {
        return Err(DbError::TransactionUnavailable);
    }
    connection.state.set(ConnectionState::Unusable);
    connection.raw.query("BEGIN TRANSACTION").await.map_err(|error| {
        DbError::TransactionBegin {
            source: Box::new(js_error("Beginning DuckDB transaction", error)),
        }
    })?;
    connection.state.set(ConnectionState::Active);
    Ok(DbTransaction { connection, completed: false })
}

impl DbTransaction<'_> {
    pub fn connection(&mut self) -> &DbConnection {
        self.connection
    }

    pub async fn query(&mut self, sql: &str) -> Result<JsValue, DbError> {
        self.connection()
            .query(sql)
            .await
            .map_err(|error| js_error("Executing transactional DuckDB query", error))
    }

    pub async fn commit(mut self) -> Result<(), DbError> {
        match self.connection.raw.query("COMMIT").await {
            Ok(_) => {
                self.connection.state.set(ConnectionState::Ready);
                self.completed = true;
                Ok(())
            }
            Err(error) => {
                let commit = DbError::TransactionCommit {
                    source: Box::new(js_error("Committing DuckDB transaction", error)),
                };
                self.finish_rollback(Err(commit)).await
            }
        }
    }

    pub async fn rollback(mut self) -> Result<(), DbError> {
        self.finish_rollback(Ok(())).await
    }

    pub async fn complete<T>(self, result: Result<T, DbError>) -> Result<T, DbError> {
        match result {
            Ok(value) => {
                self.commit().await?;
                Ok(value)
            }
            Err(error) => match self.rollback().await {
                Ok(()) => Err(error),
                Err(rollback) => Err(DbError::TransactionCleanup {
                    operation: Box::new(error),
                    rollback: Box::new(rollback),
                }),
            },
        }
    }

    async fn finish_rollback(&mut self, original: Result<(), DbError>) -> Result<(), DbError> {
        match self.connection.raw.query("ROLLBACK").await {
            Ok(_) => {
                self.connection.state.set(ConnectionState::Ready);
                self.completed = true;
                original
            }
            Err(error) => {
                let rollback = DbError::TransactionRollback {
                    source: Box::new(js_error("Rolling back DuckDB transaction", error)),
                };
                match original {
                    Ok(()) => Err(rollback),
                    Err(operation) => Err(DbError::TransactionCleanup {
                        operation: Box::new(operation),
                        rollback: Box::new(rollback),
                    }),
                }
            }
        }
    }
}

impl Drop for DbTransaction<'_> {
    fn drop(&mut self) {
        if !self.completed {
            self.connection.state.set(ConnectionState::Unusable);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transaction_errors_preserve_original_and_rollback() {
        let error = DbError::TransactionCleanup {
            operation: Box::new(DbError::Decode("original query failed".into())),
            rollback: Box::new(DbError::TransactionRollback {
                source: Box::new(DbError::Decode("rollback failed".into())),
            }),
        };
        let description = error.to_string();
        assert!(description.contains("original query failed"));
        assert!(description.contains("rollback failed"));
    }

    #[test]
    fn transaction_state_distinguishes_active_and_unusable() {
        assert_ne!(ConnectionState::Active, ConnectionState::Unusable);
        assert_ne!(ConnectionState::Ready, ConnectionState::Active);
    }
}
