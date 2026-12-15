use zipeek_db::native::{Connection, DatabaseSession, QueryParameter, QueryParameters, Transaction};

use crate::bulk::BULK_ROWS;
use crate::graphic::GraphicRepository;

use super::{StrokeImportError, queries};
use zipeek_assets::strokes::{StrokeRecord, StrokeSourceError};

pub struct StrokeRepository<'a>(&'a Connection);

struct GlyphRow {
    id: String,
    character: String,
    count: i32,
}

struct StrokeRow {
    glyph_id: String,
    ordinal: i32,
    path_json: String,
    median_json: String,
}

impl<'a> StrokeRepository<'a> {
    pub fn new(connection: &'a Connection) -> Self {
        Self(connection)
    }

    #[cfg(test)]
    pub fn insert(
        &self,
        source_id: &str,
        revision: &str,
        digest: &str,
        provenance: &str,
        references: &[StrokeRecord],
    ) -> Result<(), StrokeImportError> {
        let mut transaction = DatabaseSession::new(self.0).transaction()?;
        let result = self
            .insert_source(source_id, revision, digest, provenance)
            .and_then(|()| self.insert_batch(source_id, references))
            .and_then(|()| transaction.commit().map_err(Into::into));
        result.or_else(|error| rollback(&mut transaction, error))
    }

    pub fn insert_stream(
        &self,
        source_id: &str,
        revision: &str,
        digest: &str,
        provenance: &str,
        records: impl Iterator<Item = Result<StrokeRecord, StrokeSourceError>>,
    ) -> Result<usize, StrokeImportError> {
        const STROKE_BATCH_ROWS: usize = BULK_ROWS;
        let mut transaction = DatabaseSession::new(self.0).transaction()?;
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
        self.0.execute(
            queries::INSERT_SOURCE,
            QueryParameters::new(&[&source_id, &revision, &digest, &provenance]).into_driver(),
        )?;
        Ok(())
    }

    fn insert_batch(
        &self,
        source_id: &str,
        references: &[StrokeRecord],
    ) -> Result<(), StrokeImportError> {
        for chunk in references.chunks(BULK_ROWS) {
            let glyphs: Vec<GlyphRow> = chunk.iter().map(|record| {
                let character = record.character.as_char().to_string();
                GlyphRow {
                    id: format!("{source_id}:{character}"),
                    character,
                    count: record.reference.strokes.len() as i32,
                }
            }).collect();
            GraphicRepository::new(self.0).register_units(
                glyphs
                    .iter()
                    .map(|row| (row.character.clone(), Some(row.character.clone()))),
            )?;
            let mut parameters: Vec<&dyn QueryParameter> = Vec::with_capacity(glyphs.len() * 5);
            for row in &glyphs {
                parameters.extend_from_slice(&[&row.id, &row.character, &source_id, &row.character, &row.count]);
            }
            self.insert_rows(queries::INSERT_GLYPHS, 5, glyphs.len(), &parameters)?;
            let mut strokes = Vec::with_capacity(BULK_ROWS);
            for (record, glyph) in chunk.iter().zip(&glyphs) {
                if record.reference.strokes.len() != record.reference.medians.len() {
                    return Err(StrokeSourceError::Invalid(format!("Mismatched stroke geometry for {}", glyph.character)).into());
                }
                for (index, (path, median)) in record.reference.strokes.iter().zip(&record.reference.medians).enumerate() {
                    strokes.push(StrokeRow {
                        glyph_id: glyph.id.clone(),
                        ordinal: (index + 1) as i32,
                        path_json: serde_json::to_string(path)?,
                        median_json: serde_json::to_string(median)?,
                    });
                    if strokes.len() == BULK_ROWS {
                        self.insert_strokes(&strokes)?;
                        strokes.clear();
                    }
                }
            }
            if !strokes.is_empty() {
                self.insert_strokes(&strokes)?;
            }
            let mut parameters: Vec<&dyn QueryParameter> = Vec::with_capacity(glyphs.len() * 2);
            for row in &glyphs {
                parameters.extend_from_slice(&[&row.character, &row.id]);
            }
            self.insert_rows(queries::INSERT_SELECTIONS, 2, glyphs.len(), &parameters)?;
        }
        Ok(())
    }

    fn insert_strokes(&self, rows: &[StrokeRow]) -> Result<(), StrokeImportError> {
        let mut parameters: Vec<&dyn QueryParameter> = Vec::with_capacity(rows.len() * 4);
        for row in rows {
            parameters.extend_from_slice(&[&row.glyph_id, &row.ordinal, &row.path_json, &row.median_json]);
        }
        self.insert_rows(queries::INSERT_STROKES, 4, rows.len(), &parameters)
    }

    fn insert_rows(
        &self,
        prefix: &str,
        columns: usize,
        rows: usize,
        parameters: &[&dyn QueryParameter],
    ) -> Result<(), StrokeImportError> {
        DatabaseSession::new(self.0).execute_insert(
            prefix,
            columns,
            rows,
            "",
            QueryParameters::new(parameters),
        )?;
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
