use crate::learning::analysis::{AnalysisCheckpoint, checkpoint_plan, source_revision_plan};
use crate::wasm::DbError;
use super::super::PersonalHistoryError;
use super::PersonalLearningHistory;
use super::connection::{initialize, checkpoint, parameters};

impl PersonalLearningHistory {
    pub async fn save_analysis_checkpoints(
        &self,
        checkpoints: Vec<AnalysisCheckpoint>,
    ) -> Result<(), DbError> {
        let plan = checkpoint_plan(&checkpoints).map_err(PersonalHistoryError::Validation)?;
        let items = checkpoints
            .iter()
            .map(|checkpoint| checkpoint.revision.item.clone())
            .collect::<Vec<_>>();
        let source = source_revision_plan(&items).map_err(PersonalHistoryError::Validation)?;
        let database = self.database.clone();
        self.lock
            .run(move || async move {
                let mut session = database.connect().await?;
                let result = async {
                    initialize(session.connection()).await?;
                    let mut transaction = session.begin_transaction().await?;
                    let operation = async {
                        let params = parameters(&source.parameters)?;
                        transaction
                            .connection()
                            .execute_prepared(
                                &source.sql,
                                &params,
                                "Verifying recognition source revisions",
                            )
                            .await?;
                        let params = parameters(&plan.parameters)?;
                        transaction
                            .connection()
                            .execute_prepared(
                                &plan.sql,
                                &params,
                                "Saving recognition analysis checkpoints",
                            )
                            .await?;
                        Ok(())
                    }
                    .await;
                    transaction.complete(operation).await?;
                    checkpoint(session.connection(), "Checkpointing recognition analysis").await
                }
                .await;
                session.finish(result).await
            })
            .await
    }
}
