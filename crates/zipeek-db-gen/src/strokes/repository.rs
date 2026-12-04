use zipeek_db::native::{Connection, DatabaseSession, Parameters, QueryParameter, Transaction};

use crate::bulk::{BULK_ROWS, bulk_sql};

use super::{StrokeImportError, queries};
use zipeek_assets::strokes::{StrokeRecord, StrokeSourceError};

pub(super) struct StrokeRepository<'a> {
    connection: &'a Connection,
}

struct StrokeRow {
    character: String,
    count: i32,
    strokes_json: String,
    medians_json: String,
}

impl<'a> StrokeRepository<'a> {
    pub(super) fn new(connection: &'a Connection) -> Self {
        Self { connection }
    }

    #[cfg(test)]
    pub(super) fn insert(
        &self,
        source_id: &str,
        revision: &str,
        digest: &str,
        provenance: &str,
        references: &[StrokeRecord],
    ) -> Result<(), StrokeImportError> {
        let mut transaction = DatabaseSession::new(self.connection).transaction()?;
        let result = self
            .insert_source(source_id, revision, digest, provenance)
            .and_then(|()| self.insert_batch(source_id, references))
            .and_then(|()| transaction.commit().map_err(Into::into));
        result.or_else(|error| rollback(&mut transaction, error))
    }

    pub(super) fn insert_stream(
        &self,
        source_id: &str,
        revision: &str,
        digest: &str,
        provenance: &str,
        records: impl Iterator<Item = Result<StrokeRecord, StrokeSourceError>>,
    ) -> Result<usize, StrokeImportError> {
        const STROKE_BATCH_ROWS: usize = BULK_ROWS;
        let mut transaction = DatabaseSession::new(self.connection).transaction()?;
        let result = (|| {
            self.insert_source(source_id, revision, digest, provenance)?;
            let mut count = 0;
            let mut batch = Vec::with_capacity(STROKE_BATCH_ROWS);
            for record in records {
                batch.push(record?);
                if batch.len() == STROKE_BATCH_ROWS {
                    self.insert_batch(source_id, &batch)?;
                    count += batch.len();
                    batch.clear();
                    tracing::debug!(count, "Hanzi Writer import progress");
                }
            }
            if !batch.is_empty() {
                self.insert_batch(source_id, &batch)?;
                count += batch.len();
            }
            if count == 0 {
                return Err(StrokeSourceError::Invalid("No verified characters".into()).into());
            }
            transaction.commit()?;
            Ok(count)
        })();
        result.or_else(|error| rollback(&mut transaction, error))
    }

    fn insert_source(
        &self,
        source_id: &str,
        revision: &str,
        digest: &str,
        provenance: &str,
    ) -> Result<(), StrokeImportError> {
        self.connection.execute(
            queries::INSERT_SOURCE,
            Parameters::Positional(&[&source_id, &revision, &digest, &provenance]),
        )?;
        Ok(())
    }

    fn insert_batch(
        &self,
        source_id: &str,
        references: &[StrokeRecord],
    ) -> Result<(), StrokeImportError> {
        for chunk in references.chunks(BULK_ROWS) {
            let rows: Vec<StrokeRow> = chunk
                .iter()
                .map(|record| {
                    Ok(StrokeRow {
                        character: record.character.as_char().to_string(),
                        count: record.reference.strokes.len() as i32,
                        strokes_json: serde_json::to_string(&record.reference.strokes)?,
                        medians_json: serde_json::to_string(&record.reference.medians)?,
                    })
                })
                .collect::<Result<_, serde_json::Error>>()?;
            let mut parameters: Vec<&dyn QueryParameter> = Vec::with_capacity(chunk.len() * 5);
            for row in &rows {
                parameters.extend_from_slice(&[
                    &row.character,
                    &row.count,
                    &row.strokes_json,
                    &row.medians_json,
                    &source_id,
                ]);
            }
            let statement = self
                .connection
                .prepare(&bulk_sql(queries::INSERT_REFERENCES, 5, chunk.len()), true)?;
            statement
                .execute(Parameters::Positional(&parameters))?
                .drain()?;
        }
        Ok(())
    }
}

fn rollback<T>(
    transaction: &mut Transaction<'_>,
    original: StrokeImportError,
) -> Result<T, StrokeImportError> {
    match transaction.rollback() {
        Ok(()) => Err(original),
        Err(rollback) => Err(StrokeImportError::Rollback {
            original: Box::new(original),
            rollback,
        }),
    }
}
