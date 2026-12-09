use crate::lexical::LexicalImportError;
use std::time::Instant;
use zipeek_db::native::{Connection, Parameters};

pub fn publish(connection: &Connection) -> Result<(), LexicalImportError> {
    for sql in include_str!("../projections.sql")
        .split(';')
        .map(str::trim)
        .filter(|sql| !sql.is_empty())
    {
        let projection = sql.lines().next().unwrap_or_default();
        let started = Instant::now();
        tracing::info!(projection, "Lexical projection started");
        connection.execute(sql, Parameters::None)?;
        tracing::info!(
            projection,
            elapsed_ms = started.elapsed().as_millis() as u64,
            "Lexical projection completed"
        );
    }
    Ok(())
}
