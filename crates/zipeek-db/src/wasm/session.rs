use std::future::Future;

use js_sys::Uint8Array;
use wasm_bindgen::JsValue;
use web_sys::{Window, Worker};

use super::DbError;
use super::deadline::with_deadline;
use super::duckdb_api::{AccessMode, DbConnection, DuckDb, DuckDbModule};
use super::error::js_error;

const CLEANUP_STEP_TIMEOUT_MS: i32 = 10_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BackingFile {
    RegisteredDatabaseBuffer,
    PersistentReadWrite,
    Other,
}

impl BackingFile {
    fn classify(path: &str, access_mode: AccessMode, has_buffer: bool) -> Self {
        if has_buffer {
            Self::RegisteredDatabaseBuffer
        } else if path.starts_with("opfs://") && access_mode == AccessMode::ReadWrite {
            Self::PersistentReadWrite
        } else {
            Self::Other
        }
    }

    const fn requires_flush(self) -> bool {
        matches!(self, Self::PersistentReadWrite)
    }
}

async fn cleanup_step(
    window: &Window,
    operation: &'static str,
    task: impl Future<Output = Result<(), JsValue>>,
) -> Result<(), DbError> {
    let clock = window.performance();
    let started = clock.as_ref().map(|clock| clock.now());
    let result = with_deadline(window, CLEANUP_STEP_TIMEOUT_MS, operation, async {
        task.await.map_err(|error| js_error(operation, error))
    })
    .await;
    let elapsed = clock
        .as_ref()
        .zip(started)
        .map(|(clock, started)| clock.now() - started);
    match &result {
        Ok(()) => log::trace!("DuckDB cleanup: {operation}; elapsed_ms={elapsed:?}"),
        Err(error) => log::warn!("DuckDB cleanup: {operation}; elapsed_ms={elapsed:?}; {error}"),
    }
    result
}

struct WorkerGuard {
    worker: Option<Worker>,
}

impl WorkerGuard {
    fn new(url: &str) -> Result<Self, DbError> {
        Worker::new(url)
            .map(|worker| Self {
                worker: Some(worker),
            })
            .map_err(|error| js_error("Creating DuckDB worker", error))
    }

    fn worker(&self) -> &Worker {
        self.worker
            .as_ref()
            .expect("Worker guard must own its worker")
    }

    fn release(mut self) -> Worker {
        self.worker
            .take()
            .expect("Worker guard must own its worker")
    }
}

impl Drop for WorkerGuard {
    fn drop(&mut self) {
        if let Some(worker) = self.worker.take() {
            worker.terminate();
        }
    }
}

pub struct DbSession {
    pub db: DuckDb,
    pub connection: DbConnection,
    worker: Worker,
    closed: bool,
    backing_file: BackingFile,
}

impl DbSession {
    pub async fn open(
        module: &DuckDbModule,
        main_module: &str,
        main_worker: &str,
        path: &str,
        access_mode: AccessMode,
        file_bytes: Option<&Uint8Array>,
    ) -> Result<Self, DbError> {
        let worker = WorkerGuard::new(main_worker)?;
        let db = match module
            .void_logger()
            .and_then(|logger| module.async_duck_db(&logger, worker.worker().as_ref()))
            .map(DuckDb::from_raw)
        {
            Ok(db) => db,
            Err(error) => {
                return Err(js_error("Constructing DuckDB instance", error));
            }
        };
        let initialized = async {
            db.instantiate(main_module)
                .await
                .map_err(|e| js_error("Instantiating DuckDB", e))?;
            if let Some(bytes) = file_bytes {
                db.register_file_buffer(path, bytes)
                    .await
                    .map_err(|e| js_error("Registering dictionary file", e))?;
            }
            let options = module
                .open_options(path, access_mode)
                .map_err(|e| js_error("Configuring DuckDB open options", e))?;
            db.open(&options)
                .await
                .map_err(|e| js_error("Opening DuckDB", e))?;
            db.connect()
                .await
                .map_err(|e| js_error("Connecting DuckDB", e))
        }
        .await;
        match initialized {
            Ok(connection) => Ok(Self {
                db,
                connection,
                worker: worker.release(),
                closed: false,
                backing_file: BackingFile::classify(path, access_mode, file_bytes.is_some()),
            }),
            Err(error) => Err(error),
        }
    }

    async fn graceful_close(&self, window: &Window) -> Result<(), DbError> {
        cleanup_step(
            window,
            "Closing DuckDB connection",
            self.connection.close_connection(),
        )
        .await?;
        if self.backing_file.requires_flush() {
            cleanup_step(window, "Flushing DuckDB files", self.db.flush_files()).await?;
        }
        Ok(())
    }

    pub async fn close(mut self) -> Result<(), DbError> {
        let result = if self.connection.is_unusable() {
            Err(DbError::Operation {
                operation: "Closing DuckDB session",
                message: "Unusable connection; worker terminated without further SQL".into(),
            })
        } else if let Some(window) = web_sys::window() {
            self.graceful_close(&window).await
        } else {
            Err(DbError::Operation {
                operation: "Closing DuckDB session",
                message: "Browser window unavailable for bounded cleanup".into(),
            })
        };
        self.worker.terminate();
        self.closed = true;
        log::trace!("DuckDB worker termination requested");
        if let Err(error) = &result {
            log::warn!("DuckDB worker terminated after cleanup failure: {error}");
        }
        result
    }
}

impl Drop for DbSession {
    fn drop(&mut self) {
        // An abandoned future cannot await a graceful close. Terminate before
        // returning from Drop; never schedule SQL work beyond the storage lock.
        if !self.closed {
            self.worker.terminate();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{AccessMode, BackingFile};

    #[test]
    fn flush_only_persistent_writable_backing_files() {
        assert!(
            BackingFile::classify("opfs://personal.duckdb", AccessMode::ReadWrite, false)
                .requires_flush()
        );
        assert!(
            !BackingFile::classify("opfs://personal.duckdb", AccessMode::ReadOnly, false)
                .requires_flush()
        );
        assert!(
            !BackingFile::classify("dictionary.duckdb", AccessMode::ReadOnly, true)
                .requires_flush()
        );
        assert!(!BackingFile::classify(":memory:", AccessMode::ReadWrite, false).requires_flush());
    }
}
