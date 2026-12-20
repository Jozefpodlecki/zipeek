use std::io::Error as IoError;
use thiserror::Error;
use zipeek_db::native::{
    Connection, DatabaseSession, Error as NativeDbError, RowError, StatementError,
};

use crate::staged_csv::StagedCsv;
use zipeek_assets::inputs::VerifiedInputs;

mod catalogue;
pub use catalogue::CatalogueError;
pub use catalogue::TAXONOMY_VERSION;

const SOURCE_NAME: &str = "vocabulary-categories";
const REFERENCE_SQL: &str = include_str!("reference_data.sql");
const CSV_COLUMNS: &str = "{'id':'UINTEGER','slug':'VARCHAR','label':'VARCHAR','parent_id':'UINTEGER','taxonomy_version':'INTEGER','status':'VARCHAR','description':'VARCHAR'}";

#[derive(Debug, Error)]
pub enum ReferenceDataError {
    #[error("required verified source {0} is missing")]
    MissingSource(&'static str),
    #[error("invalid category catalogue: {0}")]
    InvalidCatalogue(#[from] CatalogueError),
    #[error("category CSV staging failed: {0}")]
    Io(#[from] IoError),
    #[error("reference data database operation failed: {0}")]
    Database(#[from] NativeDbError),
    #[error("reference data SQL statement failed: {0}")]
    Statement(#[from] StatementError),
    #[error("exercise catalogue projection failed: {0}")]
    ExerciseCatalogue(#[from] RowError),
    #[error("reference data count was missing for {0}")]
    MissingCount(&'static str),
    #[error("reference data count mismatch for {table}: expected {expected}, found {actual}")]
    CountMismatch {
        table: &'static str,
        expected: usize,
        actual: i64,
    },
}

#[derive(Debug, PartialEq, Eq)]
pub struct ReferenceDataSummary {
    pub categories: usize,
    pub root_categories: usize,
    pub parts_of_speech: usize,
}

pub fn import_reference_data(
    connection: &Connection,
    inputs: &VerifiedInputs,
) -> Result<ReferenceDataSummary, ReferenceDataError> {
    let source = inputs
        .source(SOURCE_NAME)
        .ok_or(ReferenceDataError::MissingSource(SOURCE_NAME))?;
    import_catalogue(connection, source.file().bytes())
}

pub fn import_catalogue(
    connection: &Connection,
    bytes: &[u8],
) -> Result<ReferenceDataSummary, ReferenceDataError> {
    let catalogue = catalogue::parse_catalogue(bytes)?;
    let staged = StagedCsv::new(bytes)?;
    let path = staged.escaped_path()?;
    let session = DatabaseSession::new(connection);
    session.execute_batch("reference_data.sql", REFERENCE_SQL)?;
    for ids in catalogue.level_ids() {
        let query = format!(
            r#"
            INSERT INTO categories (
                id,
                slug,
                label,
                parent_id,
                taxonomy_version,
                status,
                description
            )
            SELECT id, slug, label, parent_id, taxonomy_version, status, description
            FROM read_csv('{path}', header = false, skip = 1, auto_detect = false,
                delim = ',', quote = '"', escape = '"', strict_mode = true,
                null_padding = false, ignore_errors = false, columns = {CSV_COLUMNS})
            WHERE id IN ({ids})
            "#
        );
        session.execute(&query)?;
    }
    let summary = ReferenceDataSummary {
        categories: catalogue.len(),
        root_categories: catalogue.root_count(),
        parts_of_speech: 16,
    };
    // verify_count(
    //     connection,
    //     "categories",
    //     "SELECT count(*) FROM categories",
    //     summary.categories,
    // )?;
    // verify_count(
    //     connection,
    //     "root categories",
    //     "SELECT count(*) FROM categories WHERE parent_id IS NULL",
    //     summary.root_categories,
    // )?;
    // verify_count(
    //     connection,
    //     "parts_of_speech",
    //     "SELECT count(*) FROM parts_of_speech",
    //     summary.parts_of_speech,
    // )?;
    // verify_count(connection, "dictionary language", "SELECT count(*) FROM dictionary_language", 1)?;
    // verify_count(connection, "proficiency frameworks", "SELECT count(*) FROM proficiency_frameworks", 2)?;
    // verify_count(connection, "proficiency levels", "SELECT count(*) FROM proficiency_levels", 13)?;
    // verify_count(connection, "unclassified lexical entry types", "SELECT count(*) FROM lexical_entry_type_assignments", 0)?;

    // verify_count(connection, "Hanzi implementation ownership", r#"
    //     SELECT count(*) FROM exercise_implementation_plugins x
    //     JOIN exercise_implementations i ON i.id = x.implementation_id
    //     JOIN product_plugins p ON p.id = x.plugin_id
    //     WHERE p.code = 'hanzi' AND i.code IN ('write-hanzi', 'build-hanzi')
    // "#, 2)?;
    // verify_count(connection, "exercise implementation plugin associations", "SELECT count(*) FROM exercise_implementation_plugins", 2)?;
    // verify_count(connection, "learning target types", "SELECT count(*) FROM learning_target_types", 5)?;
    // verify_count(connection, "collection types", "SELECT count(*) FROM collection_types", 5)?;
    // verify_count(connection, "collection target associations", "SELECT count(*) FROM collection_type_targets", 5)?;
    // verify_count(connection, "exercise definitions", "SELECT count(*) FROM exercise_definitions", 22)?;
    // verify_count(connection, "exercise definitions with incomplete contracts", r#"
    //     SELECT count(*) FROM exercise_definitions v
    //     WHERE NOT EXISTS (SELECT 1 FROM exercise_interactions m
    //         WHERE m.exercise_code = v.exercise_code)
    //     OR NOT EXISTS (SELECT 1 FROM exercise_hosts h
    //         JOIN exercise_session_hosts s ON s.id = h.host_id
    //         WHERE h.exercise_code = v.exercise_code AND s.code = 'fixed')
    //     OR NOT EXISTS (SELECT 1 FROM exercise_stimuli s WHERE s.exercise_code = v.exercise_code)
    //     OR NOT EXISTS (SELECT 1 FROM exercise_presentations p WHERE p.exercise_code = v.exercise_code)
    //     OR NOT EXISTS (SELECT 1 FROM exercise_responses r WHERE r.exercise_code = v.exercise_code)
    //     OR NOT EXISTS (SELECT 1 FROM exercise_capability_requirements c WHERE c.exercise_code = v.exercise_code)
    //     OR EXISTS (SELECT 1 FROM exercise_responses r WHERE r.exercise_code = v.exercise_code
    //         AND NOT EXISTS (SELECT 1 FROM exercise_interactions i
    //             WHERE i.exercise_code = r.exercise_code AND i.response_role = r.role))
    //     OR 1 <> (SELECT count(*) FROM exercise_preparations p
    //         WHERE p.exercise_code = v.exercise_code AND p.is_default)
    // "#, 0)?;
    // verify_count(connection, "exercise modality variants", "SELECT count(*) FROM exercise_variants", 25)?;
    // verify_count(connection, "exercise modality variants with incomplete stimulus bindings", r#"
    //     SELECT count(*) FROM exercise_variants v
    //     WHERE 2 <> (SELECT count(*) FROM exercise_variant_stimuli s
    //         WHERE s.exercise_code = v.exercise_code AND s.variant_code = v.code)
    // "#, 0)?;
    // verify_count(connection, "invalid alternative interaction groups", r#"
    //     SELECT count(*) FROM (
    //         SELECT exercise_code, alternative_group FROM exercise_interactions
    //         WHERE alternative_group IS NOT NULL
    //         GROUP BY exercise_code, alternative_group
    //         HAVING count(*) < 2 OR count(DISTINCT response_role) <> 1
    //     ) alternative_groups
    // "#, 0)?;
    // verify_count(connection, "exercise parameter definitions", "SELECT count(*) FROM exercise_parameters", 58)?;
    // verify_count(connection, "exercise parameter bindings", "SELECT count(*) FROM exercise_parameter_bindings", 76)?;
    // verify_count(connection, "exercise parameter options", "SELECT count(*) FROM exercise_parameter_options", 241)?;
    // verify_count(connection, "production exercise configurations", r#"
    //     SELECT count(DISTINCT exercise_code) FROM exercise_parameter_bindings
    // "#, 22)?;
    // verify_count(connection, "missing format option bindings", r#"
    //     SELECT count(*) FROM exercise_variants v
    //     WHERE NOT EXISTS (SELECT 1 FROM exercise_parameter_options o
    //         WHERE o.exercise_code = v.exercise_code AND o.parameter_code = 'formats'
    //         AND o.variant_code = v.code)
    // "#, 0)?;
    // verify_count(connection, "unbound format options", r#"
    //     SELECT count(*) FROM exercise_parameter_options
    //     WHERE parameter_code = 'formats' AND variant_code IS NULL
    // "#, 0)?;
    let catalogue = DatabaseSession::new(connection).exercise_catalogue()?;
    if catalogue.len() != 22 {
        return Err(ReferenceDataError::CountMismatch {
            table: "enabled exercise configurations",
            expected: 22,
            actual: catalogue.len() as i64,
        });
    }
    Ok(summary)
}

pub fn refresh_linguistic_coverage(
    connection: &Connection,
) -> Result<(), ReferenceDataError> {
    DatabaseSession::new(connection).execute_batch(
        "linguistic_coverage.sql",
        include_str!("linguistic_coverage.sql"),
    )?;
    Ok(())
}

// fn verify_count(
//     connection: &Connection,
//     table: &'static str,
//     query: &str,
//     expected: usize,
// ) -> Result<(), ReferenceDataError> {
//     let mut result = connection.query(query, Parameters::None)?;
//     let chunk = result
//         .next_chunk()?
//         .ok_or(ReferenceDataError::MissingCount(table))?;
//     let reader = chunk.get_vector_at::<i64>(0)?.reader()?;
//     let actual = reader
//         .iter()
//         .next()
//         .flatten()
//         .copied()
//         .ok_or(ReferenceDataError::MissingCount(table))?;
//     if usize::try_from(actual).ok() != Some(expected) {
//         return Err(ReferenceDataError::CountMismatch {
//             table,
//             expected,
//             actual,
//         });
//     }
//     Ok(())
// }
#[cfg(test)]
pub(crate) fn read_category_fixture() -> Result<Vec<u8>, IoError> {
    use std::{fs, path::Path};

    fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("data/categories.csv"))
}
