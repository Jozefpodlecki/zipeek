use serde::Deserialize;
use zipeek_pedagogy::learning::LearningItem;
use crate::learning::material_progress::{self, MaterialProgressRefresh};
use crate::wasm::{DbError, duckdb_api::DbConnection, error::js_error};
use super::super::PersonalHistoryError;
use super::PersonalLearningHistory;
use super::connection::{initialize, checkpoint, parameters, decode_rows};

impl PersonalLearningHistory {
    pub async fn refresh_material_progress(
        &self,
        refresh: MaterialProgressRefresh,
    ) -> Result<bool, DbError> {
        let statements = refresh
            .statements()
            .map_err(PersonalHistoryError::Validation)?;
        let database = self.database.clone();
        self.lock
            .run(move || async move {
                let mut session = database.connect().await?;
                let result = async {
                    initialize(session.connection()).await?;
                    let mut transaction = session.begin_transaction().await?;
                    let operation = async {
                        let raw = transaction
                            .connection()
                            .query(material_progress::REVISION)
                            .await
                            .map_err(|error| {
                                js_error("Reading material progress revision", error)
                            })?;
                        #[derive(Deserialize)]
                        struct Revision {
                            revision: u32,
                        }
                        let rows: Vec<Revision> = decode_rows(raw)?;
                        let [row] = rows.as_slice() else {
                            return Err(PersonalHistoryError::Validation(
                                "Missing material progress revision".into(),
                            )
                            .into());
                        };
                        if row.revision != refresh.revision {
                            return Ok(false);
                        }
                        for statement in statements {
                            transaction
                                .connection()
                                .execute_prepared(
                                    &statement.sql,
                                    &parameters(&statement.parameters)?,
                                    "Saving material progress",
                                )
                                .await?;
                        }
                        Ok(true)
                    }
                    .await;
                    let published = transaction.complete(operation).await?;
                    if published {
                        checkpoint(session.connection(), "Checkpointing material progress").await?;
                    }
                    Ok(published)
                }
                .await;
                session.finish(result).await
            })
            .await
    }
}

pub(super) async fn mark_material_dirty(
    connection: &DbConnection,
    items: &[LearningItem],
) -> Result<(), DbError> {
    for statement in material_progress::dirty_plan(items) {
        connection
            .execute_prepared(
                &statement.sql,
                &parameters(&statement.parameters)?,
                "Invalidating material progress",
            )
            .await?;
    }
    Ok(())
}
