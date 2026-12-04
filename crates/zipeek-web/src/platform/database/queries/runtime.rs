use serde::{Deserialize, de::DeserializeOwned};
use std::rc::Rc;
use web_sys::Document;
use zipeek_db::{
    dictionary::{DictionarySchema, DictionarySchemaError},
    wasm::{BaseBundle, DuckDb},
};
use zipeek_services::{RuntimeKind, database::DatabaseService};

use super::DbError;

pub use zipeek_db::contracts::DatabaseInfo;

#[derive(Clone)]
pub struct Database {
    session: Rc<()>,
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
                session: Rc::new(()),
                handle: DatabaseHandle::Native(native),
                info: DatabaseInfo {
                    engine: info.engine,
                    native_engine: info.native_engine,
                    storage_compatibility: info.storage_compatibility,
                    row_count: info.row_count,
                },
            };
            database.validate_contract().await?;
            return Ok(database);
        }
        let bundle = BaseBundle::browser_default(document)?;
        let handle = DuckDb::from_bundle(bundle, document).await?;
        let db_info = handle.info()?;
        let database = Self {
            session: Rc::new(()),
            handle: DatabaseHandle::Browser(handle),
            info: DatabaseInfo {
                engine: db_info.engine,
                native_engine: db_info.native_engine,
                storage_compatibility: db_info.storage_compatibility,
                row_count: db_info.row_count,
            },
        };
        database.validate_contract().await?;
        log::info!(
            "Dictionary ready: {} rows, WASM engine {}",
            database.info.row_count,
            database.info.engine
        );
        Ok(database)
    }

    async fn validate_contract(&self) -> Result<(), DbError> {
        #[derive(Deserialize)]
        struct SchemaCheck {
            mismatches: u32,
        }

        for query in [
            DictionarySchema::structure_query(),
            DictionarySchema::version_query(),
        ] {
            let rows: Vec<SchemaCheck> = self.query(&query, vec![]).await?;
            let [check] = rows.as_slice() else {
                return Err(DictionarySchemaError::MissingResult.into());
            };
            DictionarySchema::validate(check.mismatches)?;
        }
        self.words(
            "SELECT * FROM lexical_entries ORDER BY id ASC LIMIT 1",
            vec![],
        )
        .await?;
        Ok(())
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
                native.query(sql, parameters).await.map_err(DbError::from)
            }
        }
    }
}

impl PartialEq for Database {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.session, &other.session)
    }
}
