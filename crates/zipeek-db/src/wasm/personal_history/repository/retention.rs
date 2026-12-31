use serde_json::{Value, json};
use std::collections::BTreeSet;
use zipeek_pedagogy::learning::LearningEvent;

use super::super::PersonalHistoryError;
use super::{PersonalLearningHistory, connection::*, recognition::reproject_items};
use crate::{
    learning::{projection::affected_items, retention::*},
    wasm::DbError,
};

impl PersonalLearningHistory {
    pub async fn prune_history(&self, request: HistoryPruneRequest) -> Result<usize, DbError> {
        request
            .validate()
            .map_err(PersonalHistoryError::Validation)?;
        let database = self.database.clone();
        self.lock
            .run(move || async move {
                let mut session = database.connect().await?;
                let result = async {
                    initialize(session.connection()).await?;
                    let mut transaction = session.begin_transaction().await?;
                    let operation = async {
                        let connection = transaction.connection();
                        let rows: Vec<Value> = decode_rows(
                            connection
                                .execute_prepared(
                                    LAST_RUN,
                                    &parameters(&[])?,
                                    "Reading history cleanup schedule",
                                )
                                .await?,
                        )?;
                        if !request
                            .due(&rows)
                            .map_err(PersonalHistoryError::Validation)?
                        {
                            return Ok(0);
                        }
                        let plan = request
                            .candidates()
                            .map_err(PersonalHistoryError::Validation)?;
                        let rows: Vec<Value> = decode_rows(
                            connection
                                .execute_prepared(
                                    &plan.sql,
                                    &parameters(&plan.parameters)?,
                                    "Selecting expired learning events",
                                )
                                .await?,
                        )?;
                        let mut affected = BTreeSet::new();
                        for row in &rows {
                            let id = row["event_id"].as_str().ok_or_else(|| {
                                PersonalHistoryError::Validation(
                                    "Missing cleanup event identity".into(),
                                )
                            })?;
                            let evidence = row["evidence"].as_str().ok_or_else(|| {
                                PersonalHistoryError::Validation("Missing cleanup evidence".into())
                            })?;
                            let event = LearningEvent::decode(evidence)
                                .map_err(PersonalHistoryError::Recording)?;
                            if event.id.0 != id {
                                return Err(PersonalHistoryError::Validation(
                                    "Cleanup event identity mismatch".into(),
                                )
                                .into());
                            }
                            affected.extend(affected_items(&event));
                            for statement in delete_event(id) {
                                connection
                                    .execute_prepared(
                                        statement.sql,
                                        &parameters(&statement.parameters)?,
                                        "Deleting expired learning event",
                                    )
                                    .await?;
                            }
                        }
                        reproject_items(
                            connection,
                            &affected.into_iter().collect::<Vec<_>>(),
                            request.now_ms,
                        )
                        .await?;
                        connection
                            .execute_prepared(
                                SAVE_RUN,
                                &parameters(&[json!(request.now_ms)])?,
                                "Saving history cleanup schedule",
                            )
                            .await?;
                        Ok(rows.len())
                    }
                    .await;
                    let removed = transaction.complete(operation).await?;
                    if removed > 0 {
                        checkpoint(session.connection(), "Checkpointing history cleanup").await?;
                    }
                    Ok(removed)
                }
                .await;
                session.finish(result).await
            })
            .await
    }
}
