use super::{ConnectionState, DbConnection};
use crate::wasm::DbError;
use zipeek_browser::js_interop::JsInteropError;
use crate::wasm::is_memory_trap;
use thiserror::Error;
use wasm_bindgen::JsValue;

#[derive(Debug, Error)]
pub enum TransactionError {
    #[error("DuckDB connection cannot begin a transaction while active or unusable")]
    Unavailable,
    #[error("Failed to begin DuckDB transaction: {0}")]
    Begin(JsInteropError),
    #[error("Failed to commit DuckDB transaction: {0}")]
    Commit(JsInteropError),
    #[error("Failed to roll back DuckDB transaction: {0}")]
    Rollback(JsInteropError),
    #[error("Transaction failed: {operation}; rollback also failed: {rollback}")]
    Cleanup {
        operation: Box<DbError>,
        rollback: Box<TransactionError>,
    },
}

pub struct DbTransaction<'a> {
    connection: &'a mut DbConnection,
    completed: bool,
}

pub(super) async fn begin(connection: &mut DbConnection) -> Result<DbTransaction<'_>, DbError> {
    if connection.state.get() != ConnectionState::Ready {
        return Err(TransactionError::Unavailable.into());
    }
    connection.state.set(ConnectionState::Unusable);
    connection
        .raw
        .query("BEGIN TRANSACTION")
        .await
        .map_err(|error| {
            TransactionError::Begin(JsInteropError::new("Beginning DuckDB transaction", error))
        })?;
    connection.state.set(ConnectionState::Active);
    Ok(DbTransaction {
        connection,
        completed: false,
    })
}

impl DbTransaction<'_> {
    pub fn connection(&mut self) -> &DbConnection {
        self.connection
    }

    pub async fn query(&mut self, sql: &str) -> Result<JsValue, DbError> {
        self.connection().query(sql).await.map_err(|error| {
            JsInteropError::new("Executing transactional DuckDB query", error).into()
        })
    }

    pub async fn commit(mut self) -> Result<(), DbError> {
        if self.connection.is_unusable() {
            return Err(TransactionError::Unavailable.into());
        }
        match self.connection.raw.query("COMMIT").await {
            Ok(_) => {
                self.connection.state.set(ConnectionState::Ready);
                self.completed = true;
                Ok(())
            }
            Err(error) => {
                let cause = JsInteropError::new("Committing DuckDB transaction", error);
                if is_memory_trap(&cause) {
                    self.connection.state.set(ConnectionState::Unusable);
                    return Err(TransactionError::Commit(cause).into());
                }
                let commit = TransactionError::Commit(cause);
                self.finish_rollback(Err(commit.into())).await
            }
        }
    }

    pub async fn rollback(mut self) -> Result<(), DbError> {
        self.finish_rollback(Ok(())).await
    }

    pub async fn complete<T>(self, result: Result<T, DbError>) -> Result<T, DbError> {
        if self.connection.is_unusable() {
            return match result {
                Err(error) => Err(error),
                Ok(_) => Err(TransactionError::Unavailable.into()),
            };
        }
        match result {
            Ok(value) => {
                self.commit().await?;
                Ok(value)
            }
            Err(operation) => match self.rollback().await {
                Ok(()) => Err(operation),
                Err(DbError::Transaction(rollback)) => Err(TransactionError::Cleanup {
                    operation: Box::new(operation),
                    rollback: Box::new(rollback),
                }
                .into()),
                Err(other) => Err(other),
            },
        }
    }

    async fn finish_rollback(&mut self, original: Result<(), DbError>) -> Result<(), DbError> {
        if self.connection.is_unusable() {
            return original.and(Err(TransactionError::Unavailable.into()));
        }
        match self.connection.raw.query("ROLLBACK").await {
            Ok(_) => {
                self.connection.state.set(ConnectionState::Ready);
                self.completed = true;
                original
            }
            Err(error) => {
                let rollback = TransactionError::Rollback(JsInteropError::new(
                    "Rolling back DuckDB transaction",
                    error,
                ));
                match original {
                    Ok(()) => Err(rollback.into()),
                    Err(operation) => Err(TransactionError::Cleanup {
                        operation: Box::new(operation),
                        rollback: Box::new(rollback),
                    }
                    .into()),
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
    fn cleanup_preserves_both_failure_phases() {
        let error = TransactionError::Cleanup {
            operation: Box::new(DbError::Decode("original query failed".into())),
            rollback: Box::new(TransactionError::Rollback(JsInteropError::new(
                "rollback",
                JsValue::from_str("rollback failed"),
            ))),
        };
        assert!(error.to_string().contains("original query failed"));
        assert!(error.to_string().contains("rollback failed"));
    }

    #[test]
    fn transaction_state_distinguishes_active_and_unusable() {
        assert_ne!(ConnectionState::Active, ConnectionState::Unusable);
        assert_ne!(ConnectionState::Ready, ConnectionState::Active);
    }
}
