use super::super::{batch::insert_stream, value::Row};
use super::rows::{
    classifiers_rows, entries_rows, entry_proficiency_rows, form_proficiency_rows,
    form_senses_rows, forms_rows, glosses_rows, grammar_links_rows, relations_rows,
    sense_categories_rows, sense_pos_rows, sense_qualifiers_rows, sense_regions_rows,
    senses_rows, source_references_rows,
};
use crate::lexical::LexicalImportError;
use zipeek_data_protocol::{Dictionary, LexicalEntry};
use zipeek_db::native::Connection;
type RowMapper = fn(&LexicalEntry, &mut Vec<Row>) -> Result<(), LexicalImportError>;
const ENTRY_TABLES: &[(&str, RowMapper)] = &[
    ("lexical_entries", entries_rows),
    ("lexical_senses", senses_rows),
    ("lexical_glosses", glosses_rows),
    ("lexical_sense_pos", sense_pos_rows),
    ("lexical_sense_categories", sense_categories_rows),
    ("lexical_sense_qualifiers", sense_qualifiers_rows),
    ("lexical_sense_regions", sense_regions_rows),
    ("lexical_forms", forms_rows),
    ("lexical_proficiency_assignments", entry_proficiency_rows),
    ("lexical_form_proficiency_assignments", form_proficiency_rows),
    ("lexical_form_senses", form_senses_rows),
    ("lexical_classifiers", classifiers_rows),
    ("lexical_grammar_links", grammar_links_rows),
    ("lexical_relations", relations_rows),
    ("lexical_source_references", source_references_rows),
];

fn mapped_rows(
    entries: &[LexicalEntry],
    map_rows: RowMapper,
) -> impl Iterator<Item = Result<Row, LexicalImportError>> + '_ {
    entries.iter().flat_map(move |entry| {
        let mut rows = Vec::new();
        let error = map_rows(entry, &mut rows).err();
        rows.into_iter().map(Ok).chain(error.into_iter().map(Err))
    })
}

pub fn insert(connection: &Connection, dictionary: &Dictionary) -> Result<(), LexicalImportError> {
    for &(table, map_rows) in ENTRY_TABLES {
        let expected_rows = match table {
            "lexical_entries" => Some(dictionary.entries.len()),
            "lexical_senses" => Some(
                dictionary
                    .entries
                    .iter()
                    .map(|entry| entry.senses.len())
                    .sum(),
            ),
            "lexical_glosses" => Some(
                dictionary
                    .entries
                    .iter()
                    .flat_map(|entry| &entry.senses)
                    .map(|sense| sense.glosses.len())
                    .sum(),
            ),
            _ => None,
        };
        insert_stream(
            connection,
            table,
            expected_rows,
            mapped_rows(&dictionary.entries, map_rows),
        )?;
    }

    Ok(())
}
