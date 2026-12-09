use super::{
    batch::insert_stream,
    value::{cell, row},
};
use crate::lexical::LexicalImportError;
use crate::lexical::ingestion::RawRecord;
use zipeek_assets::sha256_hex;
use zipeek_db::native::Connection;
pub fn insert_authored(
    connection: &Connection,
    authored: &[u32],
) -> Result<(), LexicalImportError> {
    insert_stream(
        connection,
        "lexical_authored_entries",
        Some(authored.len()),
        authored.iter().map(|&id| Ok(row![id])),
    )
}

pub fn insert_raw_records(
    connection: &Connection,
    records: &[RawRecord],
) -> Result<(), LexicalImportError> {
    insert_stream(
        connection,
        "lexical_raw_records",
        Some(records.len()),
        records.iter().map(|record| {
            Ok(row![
                record.snapshot,
                record.ordinal,
                record.line,
                &record.text,
                sha256_hex(record.text.as_bytes())
            ])
        }),
    )?;
    insert_stream(
        connection,
        "lexical_source_resolutions",
        Some(records.len()),
        records.iter().map(|record| {
            Ok(row![
                record.snapshot,
                record.ordinal,
                &record.status,
                record.entry,
                None::<String>
            ])
        }),
    )
}
