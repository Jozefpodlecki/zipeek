use crate::learning::schema;
use crate::wasm::{DbError, error::js_error};
use super::PersonalLearningHistory;
use super::connection::{initialize, checkpoint};

impl PersonalLearningHistory {
    pub async fn erase(&self) -> Result<(), DbError> {
        self.erase_statements(schema::ERASE).await
    }

    pub async fn erase_progress(&self) -> Result<(), DbError> {
        self.erase_statements(schema::ERASE_PROGRESS).await
    }

    async fn erase_statements(&self, statements: &'static str) -> Result<(), DbError> {
        let database = self.database.clone();
        self.lock
            .run(move || async move {
                let mut session = database.connect().await?;
                let result = async {
                    initialize(session.connection()).await?;
                    let mut transaction = session.begin_transaction().await?;
                    let operation = transaction
                        .connection()
                        .query(statements)
                        .await
                        .map_err(|error| js_error("Erasing learning events", error))
                        .map(|_| ());
                    transaction.complete(operation).await?;
                    checkpoint(session.connection(), "Checkpointing learning data").await
                }
                .await;
                session.finish(result).await
            })
            .await
    }
}
