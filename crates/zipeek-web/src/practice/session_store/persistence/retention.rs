use super::{super::PracticeSessionError, PracticeSessionStore};
use zipeek_db::learning::retention::HistoryPruneRequest;
use zipeek_services::database::DatabaseService;

impl PracticeSessionStore {
    pub async fn prune_browser_history(
        &self,
        database: DatabaseService,
        request: HistoryPruneRequest,
    ) -> Result<usize, PracticeSessionError> {
        let store = self.clone();
        self.locked(move || async move {
            if store.recoverable_sessions()?.blocks_new_session() {
                return Ok(0);
            }
            database
                .prune_browser_history(request)
                .await
                .map_err(|error| PracticeSessionError::Storage(error.to_string()))
        })
        .await
    }
}
