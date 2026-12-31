use crate::contracts::HistoryRow;
use crate::learning::retention::*;
use crate::learning::simulation::SimulationBatch;
use serde::de::DeserializeOwned;
use serde_json::Value;
use serde_json::json;
use std::{collections::BTreeSet, fmt::Display};
use thiserror::Error;
use zipeek_pedagogy::learning::{
    LearningEvent, LearningItem, RecordingError, analysis::ANALYSIS_BATCH_ITEMS,
};

use crate::learning::{
    analysis::*,
    material_progress::{self, MaterialProgressRefresh},
    projection,
    queries::LearningQuery,
    recording_plan, schema,
};
use crate::word_sets::*;

use super::*;

#[derive(Debug, Error)]
pub enum LearningStorageError {
    #[error(transparent)]
    Validation(#[from] RecordingError),
    #[error(transparent)]
    Statement(#[from] StatementError),
    #[error(transparent)]
    Row(#[from] RowError),
    #[error("Learning projection failed: {0}")]
    Projection(String),
    #[error("Invalid learning data: {0}")]
    InvalidData(String),
    #[error(transparent)]
    WordSetMembership(#[from] MemberCheckError),
    #[error("Invalid database parameter")]
    InvalidParameter,
    #[error("Learning JSON decoding failed: {0}")]
    Json(#[from] serde_json::Error),
    #[error("{0} read-back mismatch")]
    ReadBack(&'static str),
    #[error(transparent)]
    Transaction(#[from] Box<TransactionFailure<LearningStorageError>>),
}

pub struct NativeLearningRepository<'a>(DatabaseSession<'a>);

impl<'a> NativeLearningRepository<'a> {
    pub fn new(connection: &'a Connection) -> Self {
        Self(DatabaseSession::new(connection))
    }

    pub fn initialize(&self) -> Result<(), LearningStorageError> {
        for sql in schema::INITIALIZE
            .split(';')
            .filter(|sql| !sql.trim().is_empty())
        {
            self.execute(sql, &[])?;
        }
        Ok(())
    }

    fn execute(&self, sql: &str, values: &[Value]) -> Result<(), LearningStorageError> {
        let mut timer = QueryTimer::new("personal.learning.write", sql);
        let owned = owned_parameters(values).map_err(|_| LearningStorageError::InvalidParameter)?;
        let borrowed = owned.iter().map(|value| value.as_ref()).collect::<Vec<_>>();
        self.0.execute_with(sql, QueryParameters::new(&borrowed))?;
        timer.complete(0);
        Ok(())
    }

    fn read(&self, sql: &str, values: &[Value]) -> Result<Vec<Value>, LearningStorageError> {
        Self::read_rows(self.0.connection(), "personal.learning.read", sql, values)
    }

    fn read_rows(
        connection: &Connection,
        operation: &'static str,
        sql: &str,
        values: &[Value],
    ) -> Result<Vec<Value>, LearningStorageError> {
        let mut timer = QueryTimer::new(operation, sql);
        let owned = owned_parameters(values).map_err(|_| LearningStorageError::InvalidParameter)?;
        let borrowed = owned.iter().map(|value| value.as_ref()).collect::<Vec<_>>();
        let rows = DatabaseSession::new(connection).read_rows(
            sql,
            QueryParameters::new(&borrowed),
            None,
        )?;
        timer.complete(rows.len());
        Ok(rows)
    }

    pub fn query(&self, query: LearningQuery) -> Result<Vec<Value>, LearningStorageError> {
        let plan = query.plan().map_err(invalid_data)?;
        self.read(&plan.sql, &plan.parameters)
    }

    pub fn save_analysis_checkpoints(
        &self,
        checkpoints: &[AnalysisCheckpoint],
    ) -> Result<(), LearningStorageError> {
        let plan = checkpoint_plan(checkpoints).map_err(invalid_data)?;
        let items = checkpoints
            .iter()
            .map(|checkpoint| checkpoint.revision.item.clone())
            .collect::<Vec<_>>();
        let source = source_revision_plan(&items).map_err(invalid_data)?;
        self.transaction(|| {
            self.execute(&source.sql, &source.parameters)?;
            self.execute(&plan.sql, &plan.parameters)
        })
    }

    pub fn refresh_material_progress(
        &self,
        refresh: MaterialProgressRefresh,
    ) -> Result<bool, LearningStorageError> {
        let statements = refresh.statements().map_err(invalid_data)?;
        let mut published = false;
        self.transaction(|| {
            let revision = self.read(material_progress::REVISION, &[])?;
            let [row] = revision.as_slice() else {
                return Err(invalid_data("Missing material progress revision"));
            };
            if row["revision"].as_u64() != Some(u64::from(refresh.revision)) {
                return Ok(());
            }
            for statement in statements {
                self.execute(&statement.sql, &statement.parameters)?;
            }
            published = true;
            Ok(())
        })?;
        Ok(published)
    }

    fn transaction(
        &self,
        operation: impl FnOnce() -> Result<(), LearningStorageError>,
    ) -> Result<(), LearningStorageError> {
        self.0
            .with_transaction(|_| operation())
            .map_err(|error| match error {
                TransactionFailure::Operation(error) => error,
                other => LearningStorageError::Transaction(Box::new(other)),
            })
    }

    pub fn import_simulation_batch(&self, rows: &[HistoryRow]) -> Result<(), LearningStorageError> {
        let batch = SimulationBatch::prepare(rows).map_err(invalid_data)?;
        self.transaction(|| {
            for insert in batch.inserts {
                self.execute(&insert.sql, &insert.parameters)?;
            }
            let items = batch.affected.keys().cloned().collect::<Vec<_>>();
            for (item, as_of) in batch.affected {
                let rows = self.read(
                    schema::ITEM_RECOGNITION_EVIDENCE,
                    &[
                        Value::String(item.domain().into()),
                        Value::String(item.key()),
                    ],
                )?;
                let values = projection::project_rows(&item, decode(rows)?, as_of)
                    .map_err(LearningStorageError::Projection)?;
                self.execute(schema::SAVE_RECOGNITION, &values)?;
            }
            for statement in material_progress::dirty_plan(&items) {
                self.execute(&statement.sql, &statement.parameters)?;
            }
            for items in items.chunks(ANALYSIS_BATCH_ITEMS) {
                let source = source_revision_plan(items).map_err(invalid_data)?;
                self.execute(&source.sql, &source.parameters)?;
            }
            Ok(())
        })
    }

    pub fn record(&self, id: &str, evidence: &str) -> Result<(), LearningStorageError> {
        let plan = recording_plan(id, evidence)?;
        let event = LearningEvent::decode(evidence)?;
        self.transaction(|| {
            let existing = self.read(schema::READ_EVENT, &[Value::String(id.into())])?;
            if let Some(row) = existing.first() {
                return if row["evidence"] == evidence {
                    Ok(())
                } else {
                    Err(RecordingError::Conflict(id.into()).into())
                };
            }
            for statement in plan {
                self.execute(statement.sql, &statement.parameters)?;
            }
            let items = projection::affected_items(&event)
                .into_iter()
                .collect::<Vec<_>>();
            self.reproject_items(&items, event.completed_at.utc_ms)?;
            Ok(())
        })?;
        let rows = self.read(schema::READ_EVENT, &[Value::String(id.into())])?;
        if rows.len() != 1 || rows[0]["evidence"] != evidence {
            return Err(LearningStorageError::ReadBack("Learning event"));
        }
        Ok(())
    }

    fn reproject_items(
        &self,
        items: &[LearningItem],
        as_of_ms: i64,
    ) -> Result<(), LearningStorageError> {
        for item in items {
            let rows = self.read(
                schema::ITEM_RECOGNITION_EVIDENCE,
                &[
                    Value::String(item.domain().into()),
                    Value::String(item.key()),
                ],
            )?;
            let values = projection::project_rows(item, decode(rows)?, as_of_ms)
                .map_err(LearningStorageError::Projection)?;
            self.execute(schema::SAVE_RECOGNITION, &values)?;
        }
        for statement in material_progress::dirty_plan(items) {
            self.execute(&statement.sql, &statement.parameters)?;
        }
        for batch in items.chunks(ANALYSIS_BATCH_ITEMS) {
            let source = source_revision_plan(batch).map_err(invalid_data)?;
            self.execute(&source.sql, &source.parameters)?;
        }
        Ok(())
    }

    pub fn word_sets(&self) -> Result<Option<Vec<UserWordSet>>, LearningStorageError> {
        assemble(
            decode(self.read(READ_STATE, &[])?)?,
            decode(self.read(READ_SETS, &[])?)?,
            decode(self.read(READ_MEMBERS, &[])?)?,
        )
        .map_err(invalid_data)
    }

    pub fn replace_word_sets(
        &self,
        dictionary: &Connection,
        change: ReplaceWordSets,
    ) -> Result<(), LearningStorageError> {
        change.validate().map_err(invalid_data)?;
        if let Some(sets) = &change.replacement {
            for check in member_checks(sets).map_err(invalid_data)? {
                let statement = check.statement();
                let rows = Self::read_rows(
                    dictionary,
                    "native.dictionary.word_sets.membership",
                    statement.sql,
                    &statement.parameters,
                )?;
                check.verify(decode(rows)?)?;
            }
        }
        let statements = change.statements().map_err(invalid_data)?;
        self.transaction(|| {
            change
                .check_current(&self.word_sets()?)
                .map_err(invalid_data)?;
            for statement in statements {
                self.execute(statement.sql, &statement.parameters)?;
            }
            if self.word_sets()? != change.replacement {
                return Err(LearningStorageError::ReadBack("Word Set transaction"));
            }
            Ok(())
        })?;
        if self.word_sets()? != change.replacement {
            return Err(LearningStorageError::ReadBack("Word Set commit"));
        }
        Ok(())
    }

    pub fn erase(&self) -> Result<(), LearningStorageError> {
        self.erase_statements(schema::ERASE)
    }

    pub fn erase_progress(&self) -> Result<(), LearningStorageError> {
        self.erase_statements(schema::ERASE_PROGRESS)
    }

    fn erase_statements(&self, statements: &str) -> Result<(), LearningStorageError> {
        self.transaction(|| {
            for sql in statements.split(';').filter(|sql| !sql.trim().is_empty()) {
                self.execute(sql, &[])?;
            }
            Ok(())
        })
    }
}

fn invalid_data(error: impl Display) -> LearningStorageError {
    LearningStorageError::InvalidData(error.to_string())
}

fn decode<T: DeserializeOwned>(rows: Vec<Value>) -> Result<Vec<T>, LearningStorageError> {
    rows.into_iter()
        .map(|row| serde_json::from_value(row).map_err(Into::into))
        .collect()
}

impl NativeLearningRepository<'_> {
    pub fn prune_history(
        &self,
        request: HistoryPruneRequest,
    ) -> Result<usize, LearningStorageError> {
        request.validate().map_err(invalid_data)?;
        let mut removed = 0;
        self.transaction(|| {
            if !request
                .due(&self.read(LAST_RUN, &[])?)
                .map_err(invalid_data)?
            {
                return Ok(());
            }
            let plan = request.candidates().map_err(invalid_data)?;
            let rows = self.read(&plan.sql, &plan.parameters)?;
            let mut affected = BTreeSet::new();
            for row in &rows {
                let id = row["event_id"]
                    .as_str()
                    .ok_or_else(|| invalid_data("Missing cleanup event identity"))?;
                let evidence = row["evidence"]
                    .as_str()
                    .ok_or_else(|| invalid_data("Missing cleanup evidence"))?;
                let event = LearningEvent::decode(evidence)?;
                if event.id.0 != id {
                    return Err(invalid_data("Cleanup event identity mismatch"));
                }
                affected.extend(projection::affected_items(&event));
                for statement in delete_event(id) {
                    self.execute(statement.sql, &statement.parameters)?;
                }
            }
            self.reproject_items(&affected.into_iter().collect::<Vec<_>>(), request.now_ms)?;
            self.execute(SAVE_RUN, &[json!(request.now_ms)])?;
            removed = rows.len();
            Ok(())
        })?;
        Ok(removed)
    }
}
