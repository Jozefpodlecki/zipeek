use super::{
    batch::insert_stream,
    value::{cell, row},
};
use crate::lexical::LexicalImportError;
use zipeek_data_protocol::Dictionary;
use zipeek_db::native::Connection;

pub fn insert(connection: &Connection, dictionary: &Dictionary) -> Result<(), LexicalImportError> {
    insert_stream(
        connection,
        "example_sentences",
        Some(dictionary.example_sentences.len()),
        dictionary.example_sentences.iter().map(|sentence| {
            Ok(row![
                sentence.id.get(),
                &sentence.content.chinese,
                &sentence.traditional,
                &sentence.content.english,
                &sentence.content.pinyin,
                sentence.source_kind,
                sentence
                    .model_provenance
                    .as_ref()
                    .map(|model| model.provider.as_str()),
                sentence
                    .model_provenance
                    .as_ref()
                    .map(|model| model.model.as_str()),
                sentence.review_status
            ])
        }),
    )?;
    insert_stream(
        connection,
        "entry_example_sentences",
        Some(dictionary.entry_example_sentences.len()),
        dictionary.entry_example_sentences.iter().map(|link| {
            Ok(row![
                link.entry_id.get(),
                link.sentence_id.get(),
                link.sense_id.map(|id| id.get()),
                link.sense_id.map_or(0, |id| id.get()),
                link.display_order
            ])
        }),
    )?;
    insert_stream(
        connection,
        "example_sentence_sources",
        None,
        dictionary.example_sentences.iter().flat_map(|sentence| {
            sentence
                .content
                .sources
                .iter()
                .enumerate()
                .map(move |(index, source)| {
                    Ok(row![
                        sentence.id.get(),
                        index + 1,
                        source.snapshot_id.get(),
                        source.record_id.get(),
                        &source.original_text
                    ])
                })
        }),
    )?;

    Ok(())
}
