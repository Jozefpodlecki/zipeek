use super::super::PersonalHistoryError;
use super::connection::{decode_rows, parameters};
use super::material_progress::mark_material_dirty;
use crate::learning::{
    analysis::source_revision_plan,
    projection::{affected_items, project_rows},
    schema,
};
use crate::wasm::{DbError, duckdb_api::DbConnection};
use serde_json::Value;
use zipeek_pedagogy::learning::{LearningEvent, analysis::ANALYSIS_BATCH_ITEMS};

pub(super) async fn update_recognition(
    connection: &DbConnection,
    event: &LearningEvent,
) -> Result<(), DbError> {
    let items = affected_items(event).into_iter().collect::<Vec<_>>();
    for item in &items {
        let params = parameters(&[
            Value::String(item.domain().into()),
            Value::String(item.key()),
        ])?;
        let raw = connection
            .execute_prepared(
                schema::ITEM_RECOGNITION_EVIDENCE,
                &params,
                "Reading recognition evidence",
            )
            .await?;
        let rows = decode_rows(raw)?;
        let values = project_rows(item, rows, event.completed_at.utc_ms)
            .map_err(PersonalHistoryError::Validation)?;
        let params = parameters(&values)?;
        connection
            .execute_prepared(
                schema::SAVE_RECOGNITION,
                &params,
                "Saving recognition projection",
            )
            .await?;
    }
    mark_material_dirty(connection, &items).await?;
    for batch in items.chunks(ANALYSIS_BATCH_ITEMS) {
        let source = source_revision_plan(batch).map_err(PersonalHistoryError::Validation)?;
        let params = parameters(&source.parameters)?;
        connection
            .execute_prepared(&source.sql, &params, "Updating recognition source revision")
            .await?;
    }
    Ok(())
}
