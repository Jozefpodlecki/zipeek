use super::LexicalImportError;
use crate::bulk::bulk_sql;
use serde::Serialize;
use serde_json::Value;
use zipeek_data_protocol::{Dictionary, LexicalEntry, SourceReference};
use zipeek_db::native::{Connection, Parameters, QueryParameter};

pub(crate) const TABLES: &[&str] = &[
    "lexical_metadata",
    "lexical_source_snapshots",
    "lexical_retired_ids",
    "lexical_source_omissions",
    "lexical_senses",
    "lexical_glosses",
    "lexical_sense_pos",
    "lexical_sense_categories",
    "lexical_sense_qualifiers",
    "lexical_sense_regions",
    "lexical_forms",
    "lexical_form_senses",
    "lexical_classifiers",
    "lexical_grammar_links",
    "lexical_relations",
    "lexical_source_references",
    "lexical_raw_records",
    "lexical_source_resolutions",
    "lexical_search_updates",
    "lexical_authored_entries",
    "example_sentences",
    "entry_example_sentences",
    "example_sentence_sources",
    "difficulty_frameworks",
    "difficulty_levels",
    "difficulty_metrics",
    "difficulty_metric_rubrics",
    "difficulty_calibration_examples",
    "difficulty_calibration_values",
    "difficulty_assessments",
    "difficulty_assessment_values",
];
const BATCH_ROWS: usize = 256;

fn is_han(character: char) -> bool {
    matches!(u32::from(character), 0x3007 | 0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0xF900..=0xFAFF | 0x20000..=0x2A6DF | 0x2A700..=0x2B73F | 0x2B740..=0x2B81F | 0x2B820..=0x2CEAF | 0x2CEB0..=0x2EBEF | 0x2EBF0..=0x2EE5F | 0x2F800..=0x2FA1F | 0x30000..=0x3134F | 0x31350..=0x323AF | 0x323B0..=0x3347F)
}

enum Cell {
    Text(Option<String>),
    Integer(i64),
}

type Row = Vec<Cell>;

impl Cell {
    fn parameter(&self) -> &dyn QueryParameter {
        match self {
            Self::Text(value) => value,
            Self::Integer(value) => value,
        }
    }
}

trait SqlCell {
    fn into_cell(self) -> Result<Cell, LexicalImportError>;
}

impl SqlCell for &str {
    fn into_cell(self) -> Result<Cell, LexicalImportError> {
        Ok(Cell::Text(Some(self.to_owned())))
    }
}
impl SqlCell for &String {
    fn into_cell(self) -> Result<Cell, LexicalImportError> {
        self.as_str().into_cell()
    }
}
impl SqlCell for String {
    fn into_cell(self) -> Result<Cell, LexicalImportError> {
        Ok(Cell::Text(Some(self)))
    }
}
impl SqlCell for u32 {
    fn into_cell(self) -> Result<Cell, LexicalImportError> {
        Ok(Cell::Integer(i64::from(self)))
    }
}
impl SqlCell for usize {
    fn into_cell(self) -> Result<Cell, LexicalImportError> {
        Ok(Cell::Integer(
            i64::try_from(self).map_err(|_| LexicalImportError::IntegerRange)?,
        ))
    }
}
impl<T: SqlCell> SqlCell for Option<T> {
    fn into_cell(self) -> Result<Cell, LexicalImportError> {
        match self {
            Some(value) => value.into_cell(),
            None => Ok(Cell::Text(None)),
        }
    }
}
impl SqlCell for &Option<String> {
    fn into_cell(self) -> Result<Cell, LexicalImportError> {
        self.as_deref().into_cell()
    }
}

fn label(value: impl Serialize) -> Result<Cell, LexicalImportError> {
    match serde_json::to_value(value)? {
        Value::String(text) => Ok(Cell::Text(Some(text))),
        _ => Err(LexicalImportError::InvalidLabel),
    }
}

macro_rules! enum_cells {
    ($($name:ident),+ $(,)?) => {$(
        impl SqlCell for zipeek_data_protocol::$name {
            fn into_cell(self) -> Result<Cell, LexicalImportError> { label(self) }
        }
        impl SqlCell for &zipeek_data_protocol::$name {
            fn into_cell(self) -> Result<Cell, LexicalImportError> { (*self).into_cell() }
        }
    )+};
}
enum_cells!(
    EntryKind,
    ExpressionSubtype,
    FormKind,
    GrammaticalClass,
    UsageQualifier,
    GrammarRole,
    RelationKind,
    SourceKind,
    ReviewStatus,
    SourceLicenseStatus,
    SentenceSourceKind
);

impl SqlCell for zipeek_data_protocol::Hsk2Band {
    fn into_cell(self) -> Result<Cell, LexicalImportError> {
        Ok(Cell::Integer(self as i64))
    }
}
impl SqlCell for zipeek_data_protocol::Hsk3Band {
    fn into_cell(self) -> Result<Cell, LexicalImportError> {
        Ok(Cell::Integer(self as i64))
    }
}
fn cell(value: impl SqlCell) -> Result<Cell, LexicalImportError> {
    value.into_cell()
}

macro_rules! row {
    ($($value:expr),+ $(,)?) => { vec![$(cell($value)?),+] };
}

fn insert_rows(
    connection: &Connection,
    table: &'static str,
    rows: &[Row],
) -> Result<(), LexicalImportError> {
    for chunk in rows.chunks(BATCH_ROWS) {
        let sql = bulk_sql(&format!("INSERT INTO {table}"), chunk[0].len(), chunk.len());
        let parameters: Vec<&dyn QueryParameter> =
            chunk.iter().flatten().map(Cell::parameter).collect();
        let error = |source| LexicalImportError::Insert { table, source };
        let statement = connection.prepare(&sql, true).map_err(error)?;
        statement
            .execute(Parameters::Positional(&parameters))
            .map_err(error)?
            .drain()
            .map_err(error)?;
    }
    Ok(())
}

fn source_row(
    entry: u32,
    sense: Option<u32>,
    form: Option<usize>,
    order: usize,
    source: &SourceReference,
) -> Result<Row, LexicalImportError> {
    Ok(row![
        entry,
        sense,
        form,
        order,
        source.snapshot_id.get(),
        source.record_id.get(),
        &source.original_text
    ])
}

fn entries_rows(entry: &LexicalEntry, rows: &mut Vec<Row>) -> Result<(), LexicalImportError> {
    let id = entry.id.get();
    rows.push(row![
        id,
        &entry.simplified,
        &entry.traditional,
        zipeek_core::cedict::display_pronunciation(&entry.pinyin),
        zipeek_core::cedict::normalize_pronunciation(&entry.pinyin),
        entry.hsk.as_ref().and_then(|h| h.hsk2),
        entry.hsk.as_ref().and_then(|h| h.hsk3),
        entry.frequency_rank,
        entry.kind,
        entry.expression_subtype,
        &entry.literal_gloss,
        &entry.origin,
        &entry.story,
        entry.review_status,
        entry.simplified.chars().filter(|c| is_han(*c)).count(),
        entry.simplified.chars().count()
    ]);
    Ok(())
}

fn senses_rows(entry: &LexicalEntry, rows: &mut Vec<Row>) -> Result<(), LexicalImportError> {
    let id = entry.id.get();
    for (index, sense) in entry.senses.iter().enumerate() {
        rows.push(row![
            sense.id.get(),
            id,
            index + 1,
            &sense.definition,
            &sense.definition_zh,
            &sense.usage_note
        ]);
    }
    Ok(())
}

fn glosses_rows(entry: &LexicalEntry, rows: &mut Vec<Row>) -> Result<(), LexicalImportError> {
    for sense in &entry.senses {
        let sid = sense.id.get();
        for (index, gloss) in sense.glosses.iter().enumerate() {
            rows.push(row![sid, index + 1, gloss]);
        }
    }
    Ok(())
}

fn sense_pos_rows(entry: &LexicalEntry, rows: &mut Vec<Row>) -> Result<(), LexicalImportError> {
    for sense in &entry.senses {
        let sid = sense.id.get();
        for code in &sense.parts_of_speech {
            rows.push(row![sid, code]);
        }
    }
    Ok(())
}

fn sense_categories_rows(
    entry: &LexicalEntry,
    rows: &mut Vec<Row>,
) -> Result<(), LexicalImportError> {
    for sense in &entry.senses {
        let sid = sense.id.get();
        for category in &sense.category_ids {
            rows.push(row![sid, category.get()]);
        }
    }
    Ok(())
}

fn sense_qualifiers_rows(
    entry: &LexicalEntry,
    rows: &mut Vec<Row>,
) -> Result<(), LexicalImportError> {
    for sense in &entry.senses {
        let sid = sense.id.get();
        for qualifier in &sense.qualifiers {
            rows.push(row![sid, qualifier]);
        }
    }
    Ok(())
}

fn sense_regions_rows(entry: &LexicalEntry, rows: &mut Vec<Row>) -> Result<(), LexicalImportError> {
    for sense in &entry.senses {
        let sid = sense.id.get();
        for region in &sense.regions {
            rows.push(row![sid, region]);
        }
    }
    Ok(())
}

fn forms_rows(entry: &LexicalEntry, rows: &mut Vec<Row>) -> Result<(), LexicalImportError> {
    let id = entry.id.get();
    for (index, form) in entry.forms.iter().enumerate() {
        rows.push(row![
            id,
            index + 1,
            form.kind,
            &form.simplified,
            &form.traditional,
            zipeek_core::cedict::normalize_pronunciation(&form.pinyin),
            form.hsk.as_ref().and_then(|h| h.hsk2),
            form.hsk.as_ref().and_then(|h| h.hsk3)
        ]);
    }
    Ok(())
}

fn form_senses_rows(entry: &LexicalEntry, rows: &mut Vec<Row>) -> Result<(), LexicalImportError> {
    let id = entry.id.get();
    for (index, form) in entry.forms.iter().enumerate() {
        for sense in &form.sense_ids {
            rows.push(row![id, index + 1, sense.get()]);
        }
    }
    Ok(())
}

fn classifiers_rows(entry: &LexicalEntry, rows: &mut Vec<Row>) -> Result<(), LexicalImportError> {
    for sense in &entry.senses {
        let sid = sense.id.get();
        for (index, target) in sense.classifiers.iter().enumerate() {
            rows.push(row![
                sid,
                index + 1,
                target.entry_id.get(),
                target.sense_id.map(|v| v.get())
            ]);
        }
    }
    Ok(())
}

fn grammar_links_rows(entry: &LexicalEntry, rows: &mut Vec<Row>) -> Result<(), LexicalImportError> {
    for sense in &entry.senses {
        let sid = sense.id.get();
        for grammar in &sense.grammar {
            rows.push(row![
                sid,
                grammar.pattern_id.get(),
                grammar.role,
                &grammar.note
            ]);
        }
    }
    Ok(())
}

fn relations_rows(entry: &LexicalEntry, rows: &mut Vec<Row>) -> Result<(), LexicalImportError> {
    let id = entry.id.get();
    for (index, relation) in entry.relations.iter().enumerate() {
        rows.push(row![
            id,
            Option::<u32>::None,
            index + 1,
            relation.kind,
            relation.target.entry_id.get(),
            relation.target.sense_id.map(|v| v.get())
        ]);
    }
    for sense in &entry.senses {
        let sid = sense.id.get();
        for (index, relation) in sense.relations.iter().enumerate() {
            rows.push(row![
                id,
                sid,
                index + 1,
                relation.kind,
                relation.target.entry_id.get(),
                relation.target.sense_id.map(|v| v.get())
            ]);
        }
    }
    Ok(())
}

fn source_references_rows(
    entry: &LexicalEntry,
    rows: &mut Vec<Row>,
) -> Result<(), LexicalImportError> {
    let id = entry.id.get();
    for (index, source) in entry.sources.iter().enumerate() {
        rows.push(source_row(id, None, None, index + 1, source)?);
    }
    for (form_index, form) in entry.forms.iter().enumerate() {
        for (index, source) in form.sources.iter().enumerate() {
            rows.push(source_row(
                id,
                None,
                Some(form_index + 1),
                index + 1,
                source,
            )?);
        }
    }
    for sense in &entry.senses {
        let sid = sense.id.get();
        for (index, source) in sense.sources.iter().enumerate() {
            rows.push(source_row(id, Some(sid), None, index + 1, source)?);
        }
    }
    Ok(())
}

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
    ("lexical_form_senses", form_senses_rows),
    ("lexical_classifiers", classifiers_rows),
    ("lexical_grammar_links", grammar_links_rows),
    ("lexical_relations", relations_rows),
    ("lexical_source_references", source_references_rows),
];

pub(super) struct LexicalRepository<'a> {
    connection: &'a Connection,
}

impl<'a> LexicalRepository<'a> {
    pub(super) fn new(connection: &'a Connection) -> Self {
        Self { connection }
    }

    pub(super) fn insert(
        &self,
        dictionary: &Dictionary,
        digest: &str,
    ) -> Result<(), LexicalImportError> {
        let connection = self.connection;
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
        for omissions in dictionary.omissions.chunks(BATCH_ROWS) {
            let rows = omissions
                .iter()
                .map(|o| Ok(row![o.snapshot_id.get(), o.record_id.get(), &o.reason]))
                .collect::<Result<Vec<_>, LexicalImportError>>()?;
            insert_rows(connection, "lexical_source_omissions", &rows)?;
        }
        for &(table, map_rows) in ENTRY_TABLES {
            let mut rows = Vec::new();
            for entry in &dictionary.entries {
                map_rows(entry, &mut rows)?;
                if rows.len() >= BATCH_ROWS {
                    insert_rows(connection, table, &rows)?;
                    rows.clear();
                }
            }
            insert_rows(connection, table, &rows)?;
        }
        for chunk in dictionary.example_sentences.chunks(BATCH_ROWS) {
            let rows = chunk
                .iter()
                .map(|sentence| {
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
                })
                .collect::<Result<Vec<_>, LexicalImportError>>()?;
            insert_rows(connection, "example_sentences", &rows)?;
        }
        for chunk in dictionary.entry_example_sentences.chunks(BATCH_ROWS) {
            let rows = chunk
                .iter()
                .map(|link| {
                    Ok(row![
                        link.entry_id.get(),
                        link.sentence_id.get(),
                        link.sense_id.map(|id| id.get()),
                        link.sense_id.map_or(0, |id| id.get()),
                        link.display_order
                    ])
                })
                .collect::<Result<Vec<_>, LexicalImportError>>()?;
            insert_rows(connection, "entry_example_sentences", &rows)?;
        }
        let mut rows = Vec::new();
        for sentence in &dictionary.example_sentences {
            for (index, source) in sentence.content.sources.iter().enumerate() {
                rows.push(row![
                    sentence.id.get(),
                    index + 1,
                    source.snapshot_id.get(),
                    source.record_id.get(),
                    &source.original_text
                ]);
                if rows.len() >= BATCH_ROWS {
                    insert_rows(connection, "example_sentence_sources", &rows)?;
                    rows.clear();
                }
            }
        }
        insert_rows(connection, "example_sentence_sources", &rows)?;
        for sql in include_str!("projections.sql")
            .split(';')
            .map(str::trim)
            .filter(|sql| !sql.is_empty())
        {
            connection.execute(sql, Parameters::None)?;
        }
        Ok(())
    }
}

mod difficulty;
pub(super) use difficulty::insert_difficulty;
