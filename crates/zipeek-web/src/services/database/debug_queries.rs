use std::rc::Rc;

use serde_json::{Map, Value};

use super::{Database, DbError, StorageStatistics};

#[derive(Clone, PartialEq)]
pub(crate) struct DatabaseDebugService(Rc<Database>);

impl DatabaseDebugService {
    pub(crate) fn new(database: Database) -> Self {
        Self(Rc::new(database))
    }

    pub(crate) async fn select(&self, sql: &str) -> Result<Vec<Map<String, Value>>, DbError> {
        self.0.debug_select(sql).await
    }

    pub(crate) async fn storage_statistics(&self) -> Result<StorageStatistics, DbError> {
        self.0.storage_statistics().await
    }

    pub(crate) async fn actual_storage_tags(&self) -> Result<String, DbError> {
        self.0.actual_storage_tags().await
    }
}
