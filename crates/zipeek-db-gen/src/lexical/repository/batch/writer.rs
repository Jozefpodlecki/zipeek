use super::super::value::{Cell, Row};
use crate::bulk::{BULK_ROWS, bulk_sql};
use crate::lexical::LexicalImportError;
use std::time::Instant;
use zipeek_db::native::{Connection, QueryParameter, QueryParameters};

const PROGRESS_ROWS: usize = 10_000;

pub fn insert_rows(
    connection: &Connection,
    table: &'static str,
    rows: &[Row],
) -> Result<(), LexicalImportError> {
    insert_stream(
        connection,
        table,
        Some(rows.len()),
        rows.iter().cloned().map(Ok),
    )
}

pub fn insert_stream(
    connection: &Connection,
    table: &'static str,
    expected_rows: Option<usize>,
    mut rows: impl Iterator<Item = Result<Row, LexicalImportError>>,
) -> Result<(), LexicalImportError> {
    let started = Instant::now();
    tracing::info!(
        table,
        ?expected_rows,
        batch_size = BULK_ROWS,
        "Lexical table import started"
    );
    let mut batch = rows
        .by_ref()
        .take(BULK_ROWS)
        .collect::<Result<Vec<_>, _>>()?;
    let mut inserted = 0;
    let mut reported = 0;
    let mut last_report = started;
    if !batch.is_empty() {
        let columns = batch[0].len();
        let prepared_rows = batch.len();
        let prefix = format!("INSERT INTO {table}");
        let sql = bulk_sql(&prefix, columns, prepared_rows);
        let error = |source| LexicalImportError::Insert { table, source };
        let prepare_started = Instant::now();
        let statement = connection.prepare(&sql, true).map_err(error)?;
        tracing::debug!(
            table,
            prepared_rows,
            columns,
            elapsed_ms = prepare_started.elapsed().as_millis() as u64,
            "Lexical batch statement prepared"
        );
        loop {
            let batch_started = Instant::now();
            {
                let parameters: Vec<&dyn QueryParameter> =
                    batch.iter().flatten().map(Cell::parameter).collect();
                if batch.len() == prepared_rows {
                    statement
                        .execute(QueryParameters::new(&parameters).into_driver())
                        .map_err(error)?
                        .drain()
                        .map_err(error)?;
                } else {
                    let tail_sql = bulk_sql(&prefix, columns, batch.len());
                    connection
                        .prepare(&tail_sql, true)
                        .map_err(error)?
                        .execute(QueryParameters::new(&parameters).into_driver())
                        .map_err(error)?
                        .drain()
                        .map_err(error)?;
                }
            }
            inserted += batch.len();
            tracing::debug!(
                table,
                batch_rows = batch.len(),
                inserted_rows = inserted,
                elapsed_ms = batch_started.elapsed().as_millis() as u64,
                "Lexical batch inserted"
            );
            if inserted - reported >= PROGRESS_ROWS || last_report.elapsed().as_secs() >= 5 {
                tracing::info!(
                    table,
                    inserted_rows = inserted,
                    ?expected_rows,
                    elapsed_ms = started.elapsed().as_millis() as u64,
                    "Lexical table import progress"
                );
                reported = inserted;
                last_report = Instant::now();
            }
            if batch.len() < BULK_ROWS {
                break;
            }
            batch.clear();
            for row in rows.by_ref().take(BULK_ROWS) {
                batch.push(row?);
            }
            if batch.is_empty() {
                break;
            }
        }
    }
    let elapsed = started.elapsed();
    tracing::info!(
        table,
        inserted_rows = inserted,
        elapsed_ms = elapsed.as_millis() as u64,
        rows_per_second = inserted as f64 / elapsed.as_secs_f64().max(0.001),
        "Lexical table import completed"
    );
    Ok(())
}
