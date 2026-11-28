use std::future::Future;

use web_sys::Document;

use super::duckdb_api::{AccessMode, DuckDbConnection, DuckDbModule};
use super::error::js_error;
use super::session::DbSession;
use super::{Arrow, BaseBundle, DbError};

pub(super) const PERSONAL_DATABASE_PATH: &str = "opfs://zipeek-personal-learning-v1.duckdb";

pub(super) struct PersonalDatabase {
    module: DuckDbModule,
    bundle: BaseBundle,
}

impl PersonalDatabase {
    pub(super) async fn open(document: &Document) -> Result<(Self, DbSession), DbError> {
        let bundle = BaseBundle::browser_default(document)?;
        let _arrow = Arrow::load(&bundle.module_url("arrow.mjs")?).await?;
        let module = DuckDbModule::load(&bundle.module_url("duckdb-browser.mjs")?)
            .await
            .map_err(|error| js_error("Loading personal DuckDB module", error))?;
        let database = Self { module, bundle };
        let session = database.connect().await?;
        Ok((database, session))
    }

    pub(super) async fn connect(&self) -> Result<DbSession, DbError> {
        DbSession::open(
            &self.module,
            &self.bundle.base.main_module,
            &self.bundle.base.main_worker,
            PERSONAL_DATABASE_PATH,
            AccessMode::ReadWrite,
            None,
        )
        .await
    }
}

pub(super) async fn run_transaction<T>(
    connection: &DuckDbConnection,
    operation_name: &'static str,
    operation: impl Future<Output = Result<T, DbError>>,
) -> Result<T, DbError> {
    connection
        .query("BEGIN TRANSACTION")
        .await
        .map_err(|error| js_error("Beginning personal database transaction", error))?;
    match operation.await {
        Ok(value) => {
            if let Err(error) = connection.query("COMMIT").await {
                let commit_error = js_error(operation_name, error);
                if let Err(rollback) = connection.query("ROLLBACK").await {
                    return Err(DbError::Operation {
                        operation: operation_name,
                        message: format!("{commit_error}; rollback failed: {rollback:?}"),
                    });
                }
                return Err(commit_error);
            }
            Ok(value)
        }
        Err(error) => {
            if let Err(rollback) = connection.query("ROLLBACK").await {
                return Err(DbError::Operation {
                    operation: operation_name,
                    message: format!("{error}; rollback failed: {rollback:?}"),
                });
            }
            Err(error)
        }
    }
}


pub(super) async fn finish_session<T>(
    session: DbSession,
    result: Result<T, DbError>,
) -> Result<T, DbError> {
    let closed = session.close().await;
    if let (Err(error), Err(close_error)) = (&result, &closed) {
        log::warn!("Personal storage operation failed: {error}; session cleanup also failed: {close_error}");
    }
    combine_session_result(result, closed)
}

fn combine_session_result<T>(
    operation: Result<T, DbError>,
    close: Result<(), DbError>,
) -> Result<T, DbError> {
    match (operation, close) {
        (Ok(value), Ok(())) => Ok(value),
        (Err(error), Ok(())) | (Err(error), Err(_)) => Err(error),
        (Ok(_), Err(error)) => Err(error),
    }
}

#[cfg(test)]
mod session_tests {
    use super::*;

    #[test]
    fn preserves_operation_error_when_close_also_fails() {
        let result: Result<(), DbError> = combine_session_result(
            Err(DbError::Decode("operation failed".into())),
            Err(DbError::Decode("close failed".into())),
        );
        assert!(matches!(result, Err(DbError::Decode(message)) if message == "operation failed"));
    }

    #[test]
    fn reports_close_error_after_successful_operation() {
        let result: Result<(), DbError> = combine_session_result(
            Ok(()),
            Err(DbError::Decode("close failed".into())),
        );
        assert!(matches!(result, Err(DbError::Decode(message)) if message == "close failed"));
    }
}
