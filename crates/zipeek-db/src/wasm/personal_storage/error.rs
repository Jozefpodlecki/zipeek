use thiserror::Error;

use super::super::DbError;

#[derive(Debug, Error)]
pub enum PersonalDatabaseError {
    #[error("Personal database initialization failed: {0}")]
    Initialization(#[source] Box<DbError>),
    #[error("Personal database connection failed: {0}")]
    Connection(#[source] Box<DbError>),
    #[error("Personal database cleanup failed: {0}")]
    Cleanup(#[source] Box<DbError>),
    #[error("Personal database operation failed: {operation}; cleanup also failed: {cleanup}")]
    OperationAndCleanup {
        #[source]
        operation: Box<DbError>,
        cleanup: Box<DbError>,
    },
}
