use super::LexicalImportError;
use crate::bulk::{BULK_ROWS, bulk_sql};
use std::time::Instant;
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
const PROGRESS_ROWS: usize = 10_000;

fn is_han(character: char) -> bool {
    matches!(u32::from(character), 0x3007 | 0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0xF900..=0xFAFF | 0x20000..=0x2A6DF | 0x2A700..=0x2B73F | 0x2B740..=0x2B81F | 0x2B820..=0x2CEAF | 0x2CEB0..=0x2EBEF | 0x2EBF0..=0x2EE5F | 0x2F800..=0x2FA1F | 0x30000..=0x3134F | 0x31350..=0x323AF | 0x323B0..=0x3347F)
}

#[derive(Clone)]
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
    insert_stream(connection, table, Some(rows.len()), rows.iter().cloned().map(Ok))
}

fn insert_stream(
    connection: &Connection,
    table: &'static str,
    expected_rows: Option<usize>,
    mut rows: impl Iterator<Item = Result<Row, LexicalImportError>>,
) -> Result<(), LexicalImportError> {
    let started = Instant::now();
    tracing::info!(table, ?expected_rows, batch_size = BULK_ROWS, "Lexical table import started");
    let mut batch = rows.by_ref().take(BULK_ROWS).collect::<Result<Vec<_>, _>>()?;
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
        tracing::debug!(table, prepared_rows, columns,
            elapsed_ms = prepare_started.elapsed().as_millis() as u64, "Lexical batch statement prepared");
        loop {
            let batch_started = Instant::now();
            {
                let parameters: Vec<&dyn QueryParameter> =
                    batch.iter().flatten().map(Cell::parameter).collect();
                if batch.len() == prepared_rows {
                    statement
                        .execute(Parameters::Positional(&parameters))
                        .map_err(error)?
                        .drain()
                        .map_err(error)?;
                } else {
                    let tail_sql = bulk_sql(&prefix, columns, batch.len());
                    connection.prepare(&tail_sql, true).map_err(error)?
                        .execute(Parameters::Positional(&parameters))
                        .map_err(error)?
                        .drain()
                        .map_err(error)?;
                }
            }
            inserted += batch.len();
            tracing::debug!(table, batch_rows = batch.len(), inserted_rows = inserted,
                elapsed_ms = batch_started.elapsed().as_millis() as u64, "Lexical batch inserted");
            if inserted - reported >= PROGRESS_ROWS || last_report.elapsed().as_secs() >= 5 {
                tracing::info!(table, inserted_rows = inserted, ?expected_rows,
                    elapsed_ms = started.elapsed().as_millis() as u64, "Lexical table import progress");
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
    tracing::info!(table, inserted_rows = inserted, elapsed_ms = elapsed.as_millis() as u64,
        rows_per_second = inserted as f64 / elapsed.as_secs_f64().max(0.001),
        "Lexical table import completed");
    Ok(())
}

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

pub fn insert_authored(
    connection: &Connection,
    authored: &[u32],
) -> Result<(), LexicalImportError> {
    insert_stream(connection, "lexical_authored_entries", Some(authored.len()),
        authored.iter().map(|&id| Ok(row![id])))
}

pub fn insert_raw_records(
    connection: &Connection,
    records: &[super::ingestion::RawRecord],
) -> Result<(), LexicalImportError> {
    insert_stream(connection, "lexical_raw_records", Some(records.len()),
        records.iter().map(|record| Ok(row![
            record.snapshot, record.ordinal, record.line, &record.text,
            zipeek_assets::sha256_hex(record.text.as_bytes())
        ])))?;
    insert_stream(connection, "lexical_source_resolutions", Some(records.len()),
        records.iter().map(|record| Ok(row![
            record.snapshot, record.ordinal, &record.status, record.entry, None::<String>
        ])))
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
        insert_stream(connection, "lexical_source_omissions", Some(dictionary.omissions.len()),
            dictionary.omissions.iter().map(|o| Ok(row![o.snapshot_id.get(), o.record_id.get(), &o.reason])))?;
        for &(table, map_rows) in ENTRY_TABLES {
            let expected_rows = match table {
                "lexical_entries" => Some(dictionary.entries.len()),
                "lexical_senses" => Some(dictionary.entries.iter().map(|entry| entry.senses.len()).sum()),
                "lexical_glosses" => Some(dictionary.entries.iter().flat_map(|entry| &entry.senses)
                    .map(|sense| sense.glosses.len()).sum()),
                _ => None,
            };
            insert_stream(connection, table, expected_rows, mapped_rows(&dictionary.entries, map_rows))?;
        }
        insert_stream(connection, "example_sentences", Some(dictionary.example_sentences.len()),
            dictionary.example_sentences.iter().map(|sentence| {
                Ok(row![
                    sentence.id.get(),
                    &sentence.content.chinese,
                    &sentence.traditional,
                    &sentence.content.english,
                    &sentence.content.pinyin,
                    sentence.source_kind,
                    sentence.model_provenance.as_ref().map(|model| model.provider.as_str()),
                    sentence.model_provenance.as_ref().map(|model| model.model.as_str()),
                    sentence.review_status
                ])
            }))?;
        insert_stream(connection, "entry_example_sentences", Some(dictionary.entry_example_sentences.len()),
            dictionary.entry_example_sentences.iter().map(|link| {
                Ok(row![
                    link.entry_id.get(), link.sentence_id.get(), link.sense_id.map(|id| id.get()),
                    link.sense_id.map_or(0, |id| id.get()), link.display_order
                ])
            }))?;
        insert_stream(connection, "example_sentence_sources", None,
            dictionary.example_sentences.iter().flat_map(|sentence| {
                sentence.content.sources.iter().enumerate().map(move |(index, source)| {
                    Ok(row![sentence.id.get(), index + 1, source.snapshot_id.get(),
                        source.record_id.get(), &source.original_text])
                })
            }))?;
        for sql in include_str!("projections.sql")
            .split(';')
            .map(str::trim)
            .filter(|sql| !sql.is_empty())
        {
            let projection = sql.lines().next().unwrap_or_default();
            let started = Instant::now();
            tracing::info!(projection, "Lexical projection started");
            connection.execute(sql, Parameters::None)?;
            tracing::info!(projection, elapsed_ms = started.elapsed().as_millis() as u64,
                "Lexical projection completed");
        }
        Ok(())
    }
}

mod difficulty;
pub(super) use difficulty::insert_difficulty;

#[cfg(test)]
mod batch_tests {
    use super::*;
    use crate::database::GeneratorDatabase;

    #[test]
    fn repeated_full_batches_and_tail_preserve_values() -> Result<(), Box<dyn std::error::Error>> {
        let database = GeneratorDatabase::open()?;
        let connection = database.connection();
        connection.execute(
            "CREATE TABLE batch_fixture (id BIGINT PRIMARY KEY, label VARCHAR)",
            Parameters::None,
        )?;
        let count = BULK_ROWS * 2 + 3;
        insert_stream(connection, "batch_fixture", Some(count), (0..count).map(|id| {
            let label = match id % 3 {
                0 => None,
                1 => Some("".to_owned()),
                _ => Some("汉字, 'quoted'\nline".to_owned()),
            };
            Ok(row![id, label])
        }))?;
        assert_eq!(crate::grammar::count(connection, "SELECT count(*) FROM batch_fixture")?, count as i64);
        assert_eq!(crate::grammar::count(connection,
            "SELECT count(*) FROM batch_fixture WHERE (id % 3 = 0 AND label IS NULL) OR (id % 3 = 1 AND label = '') OR (id % 3 = 2 AND label = concat('汉字, ', chr(39), 'quoted', chr(39), chr(10), 'line'))")?, count as i64);
        Ok(())
    }
}
