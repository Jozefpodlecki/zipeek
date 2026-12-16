use std::io::Error as IoError;
use thiserror::Error;
use zipeek_db::native::{
    Connection, DatabaseSession, Error as NativeDbError, Parameters, RowError, StatementError,
};

use crate::staged_csv::StagedCsv;
use zipeek_assets::inputs::VerifiedInputs;

mod catalogue;
pub use catalogue::CatalogueError;
pub use catalogue::{TAXONOMY_VERSION, category_levels};

const SOURCE_NAME: &str = "vocabulary-categories";
const CATEGORY_SOURCE: &[u8] =
    include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/data/categories.csv"));
const REFERENCE_SQL: &str = include_str!("reference_data.sql");
const CSV_COLUMNS: &str = "{'id':'UINTEGER','slug':'VARCHAR','label':'VARCHAR','parent_id':'UINTEGER','taxonomy_version':'INTEGER','status':'VARCHAR','description':'VARCHAR'}";

#[derive(Debug, Error)]
pub enum ReferenceDataError {
    #[error("required verified source {0} is missing")]
    MissingSource(&'static str),
    #[error(
        "verified categories.csv differs from the compiled classification catalogue; rebuild db-gen using the same pinned source"
    )]
    CatalogueMismatch,
    #[error("invalid embedded category catalogue: {0}")]
    InvalidCatalogue(&'static CatalogueError),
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
    if bytes != CATEGORY_SOURCE {
        return Err(ReferenceDataError::CatalogueMismatch);
    }
    catalogue::validate().map_err(|error| ReferenceDataError::InvalidCatalogue(error))?;
    let staged = StagedCsv::new(bytes)?;
    let path = staged.escaped_path()?;
    let session = DatabaseSession::new(connection);
    session.execute_batch("reference_data.sql", REFERENCE_SQL)?;
    for ids in category_levels() {
        let query = format!(
            r#"
            INSERT INTO categories (id, slug, label, parent_id, taxonomy_version, status, description)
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
        categories: category_levels().map(|ids| ids.split(',').count()).sum(),
        root_categories: category_levels()
            .next()
            .map_or(0, |ids| ids.split(',').count()),
        parts_of_speech: 16,
    };
    verify_count(
        connection,
        "categories",
        "SELECT count(*) FROM categories",
        summary.categories,
    )?;
    verify_count(
        connection,
        "root categories",
        "SELECT count(*) FROM categories WHERE parent_id IS NULL",
        summary.root_categories,
    )?;
    verify_count(
        connection,
        "parts_of_speech",
        "SELECT count(*) FROM parts_of_speech",
        summary.parts_of_speech,
    )?;
    verify_count(connection, "dictionary language", "SELECT count(*) FROM dictionary_language", 1)?;
    verify_count(connection, "proficiency frameworks", "SELECT count(*) FROM proficiency_frameworks", 2)?;
    verify_count(connection, "proficiency levels", "SELECT count(*) FROM proficiency_levels", 13)?;
    verify_count(connection, "unclassified lexical entry types", "SELECT count(*) FROM lexical_entry_type_assignments", 0)?;

    verify_count(connection, "Hanzi implementation ownership", r#"
        SELECT count(*) FROM exercise_implementation_plugins x
        JOIN exercise_implementations i ON i.id = x.implementation_id
        JOIN product_plugins p ON p.id = x.plugin_id
        WHERE p.code = 'hanzi' AND i.code IN ('write-hanzi', 'build-hanzi')
    "#, 2)?;
    verify_count(connection, "exercise implementation plugin associations", "SELECT count(*) FROM exercise_implementation_plugins", 2)?;
    verify_count(connection, "learning target types", "SELECT count(*) FROM learning_target_types", 5)?;
    verify_count(connection, "collection types", "SELECT count(*) FROM collection_types", 5)?;
    verify_count(connection, "collection target associations", "SELECT count(*) FROM collection_type_targets", 5)?;
    verify_count(connection, "exercise definitions", "SELECT count(*) FROM exercise_definitions", 22)?;
    verify_count(connection, "exercise definitions with incomplete contracts", r#"
        SELECT count(*) FROM exercise_definitions v
        WHERE NOT EXISTS (SELECT 1 FROM exercise_interactions m
            WHERE m.exercise_code = v.exercise_code)
        OR NOT EXISTS (SELECT 1 FROM exercise_hosts h
            JOIN exercise_session_hosts s ON s.id = h.host_id
            WHERE h.exercise_code = v.exercise_code AND s.code = 'fixed')
        OR NOT EXISTS (SELECT 1 FROM exercise_stimuli s WHERE s.exercise_code = v.exercise_code)
        OR NOT EXISTS (SELECT 1 FROM exercise_presentations p WHERE p.exercise_code = v.exercise_code)
        OR NOT EXISTS (SELECT 1 FROM exercise_responses r WHERE r.exercise_code = v.exercise_code)
        OR NOT EXISTS (SELECT 1 FROM exercise_capability_requirements c WHERE c.exercise_code = v.exercise_code)
        OR EXISTS (SELECT 1 FROM exercise_responses r WHERE r.exercise_code = v.exercise_code
            AND NOT EXISTS (SELECT 1 FROM exercise_interactions i
                WHERE i.exercise_code = r.exercise_code AND i.response_role = r.role))
        OR 1 <> (SELECT count(*) FROM exercise_preparations p
            WHERE p.exercise_code = v.exercise_code AND p.is_default)
    "#, 0)?;
    verify_count(connection, "exercise modality variants", "SELECT count(*) FROM exercise_variants", 25)?;
    verify_count(connection, "exercise modality variants with incomplete stimulus bindings", r#"
        SELECT count(*) FROM exercise_variants v
        WHERE 2 <> (SELECT count(*) FROM exercise_variant_stimuli s
            WHERE s.exercise_code = v.exercise_code AND s.variant_code = v.code)
    "#, 0)?;
    verify_count(connection, "invalid alternative interaction groups", r#"
        SELECT count(*) FROM (
            SELECT exercise_code, alternative_group FROM exercise_interactions
            WHERE alternative_group IS NOT NULL
            GROUP BY exercise_code, alternative_group
            HAVING count(*) < 2 OR count(DISTINCT response_role) <> 1
        ) alternative_groups
    "#, 0)?;
    verify_count(connection, "exercise parameter definitions", "SELECT count(*) FROM exercise_parameters", 58)?;
    verify_count(connection, "exercise parameter bindings", "SELECT count(*) FROM exercise_parameter_bindings", 76)?;
    verify_count(connection, "exercise parameter options", "SELECT count(*) FROM exercise_parameter_options", 241)?;
    verify_count(connection, "production exercise configurations", r#"
        SELECT count(DISTINCT exercise_code) FROM exercise_parameter_bindings
    "#, 22)?;
    verify_count(connection, "missing format option bindings", r#"
        SELECT count(*) FROM exercise_variants v
        WHERE NOT EXISTS (SELECT 1 FROM exercise_parameter_options o
            WHERE o.exercise_code = v.exercise_code AND o.parameter_code = 'formats'
            AND o.variant_code = v.code)
    "#, 0)?;
    verify_count(connection, "unbound format options", r#"
        SELECT count(*) FROM exercise_parameter_options
        WHERE parameter_code = 'formats' AND variant_code IS NULL
    "#, 0)?;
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

fn verify_count(
    connection: &Connection,
    table: &'static str,
    query: &str,
    expected: usize,
) -> Result<(), ReferenceDataError> {
    let mut result = connection.query(query, Parameters::None)?;
    let chunk = result
        .next_chunk()?
        .ok_or(ReferenceDataError::MissingCount(table))?;
    let reader = chunk.get_vector_at::<i64>(0)?.reader()?;
    let actual = reader
        .iter()
        .next()
        .flatten()
        .copied()
        .ok_or(ReferenceDataError::MissingCount(table))?;
    if usize::try_from(actual).ok() != Some(expected) {
        return Err(ReferenceDataError::CountMismatch {
            table,
            expected,
            actual,
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::artifact;

    use super::catalogue::{categories, category_definitions};
    use super::*;
    use crate::{database::GeneratorDatabase, schema::create_schema};
    use std::{collections::{BTreeMap, BTreeSet}, path::Path};
    use zipeek_db::practice::{ExerciseParameterError, ExerciseParameterValue, ResolvedExerciseValue};
    use zipeek_ai_protocol::prompts::classification;

    #[test]
    fn catalogue_codes_and_prompt_match_the_source() {
        assert_eq!(category_definitions().len(), 603);
        assert_eq!(
            category_definitions()
                .iter()
                .filter(|category| category.parent_slug.is_none())
                .count(),
            64
        );
        assert_eq!(
            categories().len(),
            categories().iter().collect::<BTreeSet<_>>().len()
        );
        let prompt = classification::single_system(category_definitions());
        for (slug, category) in categories().iter().zip(category_definitions()) {
            assert_eq!(*slug, category.slug);
            assert!(prompt.contains(&format!("- {slug}:")));
            assert!(prompt.contains(category.description));
        }
    }

    #[test]
    fn schema_is_empty_and_verified_csv_imports_nullable_hierarchy() {
        let database = GeneratorDatabase::open().unwrap();
        let connection = database.connection();
        create_schema(connection).unwrap();
        verify_count(
            connection,
            "categories",
            "SELECT count(*) FROM categories",
            0,
        )
        .unwrap();
        verify_count(
            connection,
            "parts_of_speech",
            "SELECT count(*) FROM parts_of_speech",
            0,
        )
        .unwrap();
        let manifest = Path::new(env!("CARGO_MANIFEST_DIR")).join("data/MANIFEST.toml");
        let source = zipeek_assets::inputs::verify_source_index(&manifest, SOURCE_NAME)
            .unwrap()
            .unwrap();
        let summary = import_catalogue(connection, source.bytes()).unwrap();
        assert_eq!(
            summary,
            ReferenceDataSummary {
                categories: 603,
                root_categories: 64,
                parts_of_speech: 16
            }
        );
        verify_count(connection, "fruit", "SELECT count(*) FROM categories WHERE slug = 'fruit' AND parent_id = 3 AND description LIKE 'Include:%Exclude:%'", 1).unwrap();
        verify_count(
            connection,
            "parent",
            "SELECT count(*) FROM categories WHERE slug = 'food' AND parent_id IS NULL",
            1,
        )
        .unwrap();
        verify_count(connection, "nested ancestors", "SELECT count(*) FROM category_ancestry WHERE descendant_slug = 'scientists' AND ancestor_slug = 'named_entities'", 1).unwrap();
        let snapshot = artifact::read_snapshot(connection).unwrap();
        assert_eq!(snapshot.categories.len(), categories().len());
        assert_eq!(snapshot.parts_of_speech.len(), 16);
        assert_eq!(snapshot.exercises["exercise_definitions"].len(), 22);
        let session = DatabaseSession::new(connection);
        let entries = session.exercise_catalogue().unwrap();
        assert_eq!(entries.len(), 22);
        assert_eq!(snapshot.exercises["product_plugins"].len(), 1);
        assert_eq!(snapshot.exercises["exercise_implementation_plugins"].len(), 2);
        for entry in &entries {
            let expected = match entry.exercise_code.as_str() {
                "write-hanzi" | "build-hanzi" => Some("hanzi"),
                _ => None,
            };
            assert_eq!(entry.implementation_plugin.as_deref(), expected);
        }
        assert_eq!(entries[0].exercise_code, "matching");
        assert_eq!(entries[0].category_title, "Vocabulary");
        assert_eq!(entries[0].category_order, 0);
        let translation = session.exercise_definition("sentence-translation").unwrap();
        assert_eq!(translation.verdict_authority, "translation_evaluator");
        assert_eq!(translation.implementation_code, "sentence-translation");
        assert_eq!(translation.implementation_version, 2);
        assert_eq!(translation.preparations.len(), 2);
        assert_eq!(translation.preparations[0].kind, "vocabulary");
        assert_eq!(translation.preparations[0].required_services, ["ai_text"]);
        assert_eq!(translation.preparations[1].kind, "saved_translation");
        assert!(translation.preparations[1].required_services.is_empty());
        let mixed = session.exercise_definition("spot-mistake").unwrap();
        assert_eq!(mixed.mechanics, ["span_selection", "text_input"]);
        assert_eq!(mixed.interactions[0].response_role, "error_span");
        assert_eq!(mixed.interactions[1].response_role, "replacement_text");
        assert_eq!(translation.assessment_services, ["ai_text"]);
        assert_eq!(mixed.verdict_authority, "practice_only");
        let picture = session.exercise_definition("image-vocabulary").unwrap();
        assert_eq!(picture.responses.len(), 1);
        assert_eq!(picture.responses[0].role, "selected_ids");
        assert!(!picture.responses[0].optional);
        assert!(picture.interactions.iter().all(|interaction|
            interaction.response_role == "selected_ids" &&
            interaction.alternative_group.as_deref() == Some("selection_mode")));
        assert_eq!(entries[0].variants.len(), 5);
        let multiple_choice = session.exercise_definition("multiple-choice").unwrap();
        assert_eq!(multiple_choice.variants.len(), 20);
        let media_variant = multiple_choice.variants.iter().find(|variant|
            variant.code == "audio-to-image").unwrap();
        assert_eq!(media_variant.stimuli[0].role, "prompt");
        assert_eq!(media_variant.stimuli[0].modality, "audio");
        assert_eq!(media_variant.stimuli[1].role, "options");
        assert_eq!(media_variant.stimuli[1].modality, "image");
        assert!(entries.iter().all(|entry| !entry.configuration.bindings.is_empty()));
        assert_eq!(entries.iter().map(|entry| entry.configuration.bindings.len()).sum::<usize>(), 76);
        let defaults = entries[0].configuration.resolve(None, &BTreeMap::new()).unwrap();
        assert_eq!(defaults["pair_count"].value, ResolvedExerciseValue::Scalar(ExerciseParameterValue::Integer(4)));
        assert_eq!(defaults["formats"].selected_options, ["hanzi-eng"]);
        assert_eq!(defaults["show_pinyin"].value, ResolvedExerciseValue::Scalar(ExerciseParameterValue::Boolean(true)));
        let preset = entries[0].configuration.resolve(Some("character-reading"), &BTreeMap::new()).unwrap();
        assert_eq!(preset["formats"].selected_options, ["pinyin-hanzi"]);
        let override_formats = BTreeMap::from([("formats".to_owned(), vec!["audio-hanzi".to_owned(), "hanzi-eng".to_owned()])]);
        let ordered = entries[0].configuration.resolve(Some("character-reading"), &override_formats).unwrap();
        assert_eq!(ordered["formats"].selected_options, ["audio-hanzi", "hanzi-eng"]);
        let audio_only = BTreeMap::from([("formats".to_owned(), vec!["audio-hanzi".to_owned()])]);
        let audio = entries[0].configuration.resolve(None, &audio_only).unwrap();
        assert!(!entries[0].configuration.is_visible("reverse_matching", &audio));
        let duplicate_formats = BTreeMap::from([("formats".to_owned(), vec!["hanzi-eng".to_owned(), "hanzi-eng".to_owned()])]);
        assert!(matches!(entries[0].configuration.resolve(None, &duplicate_formats), Err(ExerciseParameterError::InvalidSelection(_))));
        let counts = multiple_choice.configuration.resolve(None, &BTreeMap::new()).unwrap();
        assert_eq!(counts["counts.text"].value, ResolvedExerciseValue::Collection(vec![ExerciseParameterValue::Integer(4)]));
        assert_eq!(counts["counts.image"].selected_options, ["2", "3"]);
        assert_eq!(counts["counts.audio"].selected_options, ["2", "3"]);
        let empty_counts = BTreeMap::from([("counts.audio".to_owned(), Vec::new())]);
        assert!(multiple_choice.configuration.resolve(None, &empty_counts).is_err());
        let typed = session.exercise_definition("type").unwrap();
        let invalid_typing = BTreeMap::from([("answer_kind".to_owned(), vec!["hanzi".to_owned()])]);
        assert!(matches!(typed.configuration.resolve(None, &invalid_typing), Err(ExerciseParameterError::ExcludedCombination(_, _))));
        let typed_preset = typed.configuration.resolve(Some("hanzi-from-pinyin"), &BTreeMap::new()).unwrap();
        assert_eq!(typed_preset["prompt_kind"].selected_options, ["pinyin"]);
        assert_eq!(typed_preset["answer_kind"].selected_options, ["hanzi"]);
        let invalid_grid = BTreeMap::from([("grid_size".to_owned(), vec!["2".to_owned()])]);
        assert!(matches!(picture.configuration.resolve(None, &invalid_grid), Err(ExerciseParameterError::ExcludedCombination(_, _))));
        let writing = session.exercise_definition("write-hanzi").unwrap();
        let default_writing = writing.configuration.resolve(None, &BTreeMap::new()).unwrap();
        assert!(!writing.configuration.is_visible("prefill", &default_writing));
        let remaining = BTreeMap::from([("writing_mode".to_owned(), vec!["remaining".to_owned()])]);
        let resolved_writing = writing.configuration.resolve(None, &remaining).unwrap();
        assert!(writing.configuration.is_visible("prefill", &resolved_writing));
        assert!(session.find_exercise_definition("test-exercise").unwrap().is_none());
        assert!(session.exercise_definition("test-exercise").is_err());
    }

    #[test]
    fn mismatched_catalogue_leaves_reference_tables_empty() {
        let database = GeneratorDatabase::open().unwrap();
        let connection = database.connection();
        create_schema(connection).unwrap();
        assert!(matches!(
            import_catalogue(connection, b"incorrect"),
            Err(ReferenceDataError::CatalogueMismatch)
        ));
        verify_count(
            connection,
            "categories",
            "SELECT count(*) FROM categories",
            0,
        )
        .unwrap();
        verify_count(
            connection,
            "parts_of_speech",
            "SELECT count(*) FROM parts_of_speech",
            0,
        )
        .unwrap();
    }
}
