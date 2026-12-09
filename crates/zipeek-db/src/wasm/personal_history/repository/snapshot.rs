use crate::wasm::DbError;
use super::super::{SnapshotError, snapshot::read_snapshot_bytes};
use super::PersonalLearningHistory;
use super::connection::{initialize, checkpoint};

impl PersonalLearningHistory {
    pub async fn export_snapshot(&self) -> Result<Vec<u8>, DbError> {
        let database = self.database.clone();
        self.lock
            .run(move || async move {
                let session = database.connect().await?;
                let result = async {
                    initialize(session.connection()).await?;
                    checkpoint(session.connection(), "Checkpointing learning database").await
                }
                .await;
                session.finish(result).await?;
                read_snapshot_bytes(database.storage().map_err(SnapshotError::from)?)
                    .await
                    .map_err(DbError::from)
            })
            .await
    }
}
