use serde::{Deserialize, de::DeserializeOwned};
use web_sys::Document;
use zipeek_db::wasm::{BaseBundle, DuckDb};
use zipeek_services::{RuntimeKind, database::DatabaseService};

use super::DbError;

pub use zipeek_db::contracts::DatabaseInfo;

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct StorageStatistics {
    pub database_size: String,
    pub block_size: String,
    pub total_blocks: String,
    pub used_blocks: String,
    pub free_blocks: String,
    pub wal_size: String,
}

const STORAGE_STATISTICS_QUERY: &str = r#"
    SELECT
        CAST(database_size AS VARCHAR) AS database_size,
        CAST(block_size AS VARCHAR) AS block_size,
        CAST(total_blocks AS VARCHAR) AS total_blocks,
        CAST(used_blocks AS VARCHAR) AS used_blocks,
        CAST(free_blocks AS VARCHAR) AS free_blocks,
        CAST(wal_size AS VARCHAR) AS wal_size
    FROM pragma_database_size()
"#;

#[derive(Clone, PartialEq)]
pub struct Database {
    handle: DatabaseHandle,
    pub info: DatabaseInfo,
}

#[derive(Clone, PartialEq)]
enum DatabaseHandle {
    Browser(DuckDb),
    Native(DatabaseService),
}

impl Database {
    pub async fn open(document: &Document, native: &DatabaseService) -> Result<Self, DbError> {
        if native.runtime() == RuntimeKind::Desktop {
            let native = native.clone();
            let info = native.open().await?;
            let database = Self {
                handle: DatabaseHandle::Native(native),
                info: DatabaseInfo {
                    engine: info.engine,
                    native_engine: info.native_engine,
                    storage_compatibility: info.storage_compatibility,
                    row_count: info.row_count,
                },
            };
            database
                .words("SELECT * FROM lexical_entries ORDER BY id ASC LIMIT 1", vec![])
                .await?;
            return Ok(database);
        }
        let bundle = BaseBundle::browser_default(document)?;
        let handle = DuckDb::from_bundle(bundle, document).await?;
        let db_info = handle.info()?;
        let database = Self {
            handle: DatabaseHandle::Browser(handle),
            info: DatabaseInfo {
                engine: db_info.engine,
                native_engine: db_info.native_engine,
                storage_compatibility: db_info.storage_compatibility,
                row_count: db_info.row_count,
            },
        };
        database
            .words("SELECT * FROM lexical_entries ORDER BY id ASC LIMIT 1", vec![])
            .await?;
        log::info!(
            "Dictionary ready: {} rows, WASM engine {}",
            database.info.row_count,
            database.info.engine
        );
        Ok(database)
    }

    pub async fn actual_storage_tags(&self) -> Result<String, DbError> {
        #[derive(Deserialize)]
        struct TagRow {
            storage_tags: String,
        }
        let rows: Vec<TagRow> = self.query(
            "SELECT CAST(tags AS VARCHAR) AS storage_tags FROM duckdb_databases() WHERE database_name = current_database()",
            vec![],
        ).await?;
        rows.into_iter()
            .next()
            .map(|row| row.storage_tags)
            .ok_or_else(|| {
                DbError::Decode("DuckDB did not report the loaded database storage tags".into())
            })
    }

    pub async fn storage_statistics(&self) -> Result<StorageStatistics, DbError> {
        let mut rows: Vec<StorageStatistics> = self.query(STORAGE_STATISTICS_QUERY, vec![]).await?;
        if rows.len() != 1 {
            return Err(DbError::Decode(format!(
                "Expected one DuckDB storage statistics row, received {}",
                rows.len()
            )));
        }
        Ok(rows.remove(0))
    }

    pub async fn debug_select(
        &self,
        sql: &str,
    ) -> Result<Vec<serde_json::Map<String, serde_json::Value>>, DbError> {
        self.query(sql, vec![]).await
    }

    pub async fn query<T: DeserializeOwned>(
        &self,
        sql: &str,
        parameters: Vec<serde_json::Value>,
    ) -> Result<T, DbError> {
        match &self.handle {
            DatabaseHandle::Browser(handle) => {
                handle.query(sql, parameters).await.map_err(DbError::from)
            }
            DatabaseHandle::Native(native) => {
                native
                    .query(sql, parameters)
                    .await
                    .map_err(DbError::from)
            }
        }
    }
}

