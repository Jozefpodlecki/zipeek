use std::future::Future;

use super::super::{DbError, personal_storage::PersonalDatabase};

const HISTORY_LOCK: &str = "zipeek-personal-learning-v1";

#[derive(Clone)]
pub struct HistoryLock(PersonalDatabase);

impl HistoryLock {
    pub fn new(database: PersonalDatabase) -> Self {
        Self(database)
    }

    pub async fn run<T, F, Fut>(
        &self,
        operation: F,
    ) -> Result<T, DbError>
    where
        T: 'static,
        F: FnOnce() -> Fut + 'static,
        Fut: Future<Output = Result<T, DbError>> + 'static,
    {
        self.0.locks()?.try_exclusive(HISTORY_LOCK, operation).await
    }
}
