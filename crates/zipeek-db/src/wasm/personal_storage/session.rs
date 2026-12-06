use super::super::{
    DbError,
    duckdb_api::{DbConnection, DbTransaction},
    session::DbSession,
};
use super::PersonalDatabaseError;

pub(crate) struct PersonalDatabaseSession(DbSession);

impl PersonalDatabaseSession {
    pub(super) fn new(session: DbSession) -> Self {
        Self(session)
    }

    pub(crate) fn connection(&self) -> &DbConnection {
        &self.0.connection
    }

    pub(crate) async fn begin_transaction(&mut self) -> Result<DbTransaction<'_>, DbError> {
        self.0.connection.begin_transaction().await
    }

    pub(crate) async fn finish<T>(self, result: Result<T, DbError>) -> Result<T, DbError> {
        let closed = self.0.close().await;
        combine_session_result(result, closed)
    }

    pub async fn finish_observed<T>(
        self,
        result: Result<T, DbError>,
        observe: impl FnOnce(Option<u64>, bool),
    ) -> Result<T, DbError> {
        let clock = web_sys::window().and_then(|window| window.performance());
        let started = clock.as_ref().map(|clock| clock.now());
        let closed = self.0.close().await;
        let elapsed = clock
            .as_ref()
            .zip(started)
            .map(|(clock, started)| (clock.now() - started).round() as u64);
        observe(elapsed, closed.is_err());
        combine_session_result(result, closed)
    }
}

fn combine_session_result<T>(
    operation: Result<T, DbError>,
    close: Result<(), DbError>,
) -> Result<T, DbError> {
    match (operation, close) {
        (Ok(value), Ok(())) => Ok(value),
        (Err(error), Ok(())) => Err(error),
        (Ok(_), Err(error)) => Err(PersonalDatabaseError::Cleanup(Box::new(error)).into()),
        (Err(operation), Err(cleanup)) => Err(PersonalDatabaseError::OperationAndCleanup {
            operation: Box::new(operation),
            cleanup: Box::new(cleanup),
        }
        .into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_both_errors_when_close_also_fails() {
        let result: Result<(), DbError> = combine_session_result(
            Err(DbError::Decode("operation failed".into())),
            Err(DbError::Decode("close failed".into())),
        );
        assert!(matches!(result,
            Err(DbError::PersonalDatabase(PersonalDatabaseError::OperationAndCleanup {
                operation, cleanup,
            })) if matches!(*operation, DbError::Decode(ref message) if message == "operation failed")
                && matches!(*cleanup, DbError::Decode(ref message) if message == "close failed")
        ));
    }

    #[test]
    fn reports_typed_cleanup_error_after_successful_operation() {
        let result = combine_session_result(Ok(()), Err(DbError::Decode("close failed".into())));
        assert!(matches!(result,
            Err(DbError::PersonalDatabase(PersonalDatabaseError::Cleanup(error)))
                if matches!(*error, DbError::Decode(ref message) if message == "close failed")
        ));
    }

    #[test]
    fn preserves_success_and_operation_failure_without_cleanup_error() {
        assert_eq!(combine_session_result(Ok(42), Ok(())).unwrap(), 42);
        let failure: Result<(), DbError> =
            combine_session_result(Err(DbError::Decode("operation failed".into())), Ok(()));
        assert!(matches!(failure, Err(DbError::Decode(message)) if message == "operation failed"));
    }
}
