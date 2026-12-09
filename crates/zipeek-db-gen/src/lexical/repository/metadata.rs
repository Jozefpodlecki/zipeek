use super::{
    batch::{insert_rows, insert_stream},
    value::{cell, row},
};
use crate::lexical::LexicalImportError;
use zipeek_data_protocol::Dictionary;
use zipeek_db::native::Connection;

pub fn insert(
    connection: &Connection,
    dictionary: &Dictionary,
    digest: &str,
) -> Result<(), LexicalImportError> {
    insert_rows(
        connection,
        "lexical_metadata",
        &[row![
            dictionary.schema_version,
            dictionary.taxonomy_version,
            &dictionary.category_catalogue_sha256,
            &dictionary.grammar_catalogue_sha256,
            dictionary.entry_id_high_water,
            dictionary.sense_id_high_water,
            dictionary.sentence_id_high_water,
            digest
        ]],
    )?;
    let sources = dictionary
        .source_snapshots
        .iter()
        .map(|source| {
            Ok(row![
                source.id.get(),
                source.kind,
                &source.filename,
                &source.sha256,
                &source.attribution,
                &source.license,
                &source.upstream_reference,
                source.record_count,
                source.license_status
            ])
        })
        .collect::<Result<Vec<_>, LexicalImportError>>()?;
    insert_rows(connection, "lexical_source_snapshots", &sources)?;
    let mut retired = Vec::new();
    for id in &dictionary.retired_entry_ids {
        retired.push(row!["entry", id.get()]);
    }
    for id in &dictionary.retired_sense_ids {
        retired.push(row!["sense", id.get()]);
    }
    for id in &dictionary.retired_sentence_ids {
        retired.push(row!["sentence", id.get()]);
    }
    insert_rows(connection, "lexical_retired_ids", &retired)?;
    insert_stream(
        connection,
        "lexical_source_omissions",
        Some(dictionary.omissions.len()),
        dictionary
            .omissions
            .iter()
            .map(|o| Ok(row![o.snapshot_id.get(), o.record_id.get(), &o.reason])),
    )?;

    Ok(())
}
