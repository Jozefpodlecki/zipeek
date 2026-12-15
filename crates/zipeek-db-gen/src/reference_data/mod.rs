use std::io::Error as IoError;
use thiserror::Error;
use zipeek_db::native::{
    Connection, DatabaseSession, Error as NativeDbError, Parameters, StatementError,
};

use crate::staged_csv::StagedCsv;
use zipeek_assets::inputs::VerifiedInputs;

mod catalogue;
pub use catalogue::CatalogueError;
pub use catalogue::{TAXONOMY_VERSION, category_levels};

const SOURCE_NAME: &str = "vocabulary-categories";
const CATEGORY_SOURCE: &[u8] =
    include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/data/categories.csv"));
const POS_SQL: &str = include_str!("parts_of_speech.sql");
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
pub(crate) struct ReferenceDataSummary {
    pub categories: usize,
    pub root_categories: usize,
    pub parts_of_speech: usize,
}

pub(crate) fn import_reference_data(
    connection: &Connection,
    inputs: &VerifiedInputs,
) -> Result<ReferenceDataSummary, ReferenceDataError> {
    let source = inputs
        .source(SOURCE_NAME)
        .ok_or(ReferenceDataError::MissingSource(SOURCE_NAME))?;
    import_catalogue(connection, source.file().bytes())
}

pub(crate) fn import_catalogue(
    connection: &Connection,
    bytes: &[u8],
) -> Result<ReferenceDataSummary, ReferenceDataError> {
    if bytes != CATEGORY_SOURCE {
        return Err(ReferenceDataError::CatalogueMismatch);
    }
    catalogue::validate().map_err(|error| ReferenceDataError::InvalidCatalogue(error))?;
    let staged = StagedCsv::new(bytes)?;
    let path = staged.escaped_path()?;
    let mut transaction = DatabaseSession::new(connection).transaction()?;
    transaction.execute(POS_SQL)?;
    for statement in include_str!("exercise_catalogue.sql").lines() {
        transaction.execute(statement)?;
    }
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
        transaction.execute(&query)?;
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
    transaction.commit()?;
    Ok(summary)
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
    use std::{collections::BTreeSet, path::Path};
    use zipeek_ai_protocol::prompts::classification;

    #[test]
    fn catalogue_codes_and_prompt_match_the_source() {
        assert_eq!(category_definitions().len(), 573);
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
                categories: 573,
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
        assert_eq!(entries[0].exercise_code, "matching");
        assert_eq!(entries[0].category_title, "Vocabulary");
        assert_eq!(entries[0].category_order, 0);
        let translation = session.exercise_definition("sentence-translation").unwrap().unwrap();
        assert_eq!(translation.verdict_authority, "translation_evaluator");
        assert_eq!(translation.implementation_code, "sentence-translation");
        assert_eq!(translation.implementation_version, 2);
        assert_eq!(translation.preparations.len(), 2);
        assert_eq!(translation.preparations[0].kind, "vocabulary");
        assert_eq!(translation.preparations[0].required_services, ["ai_text"]);
        assert_eq!(translation.preparations[1].kind, "saved_translation");
        assert!(translation.preparations[1].required_services.is_empty());
        let mixed = session.exercise_definition("spot-mistake").unwrap().unwrap();
        assert_eq!(mixed.mechanics, ["span_selection", "text_input"]);
        assert_eq!(mixed.interactions[0].response_role, "error_span");
        assert_eq!(mixed.interactions[1].response_role, "replacement_text");
        assert_eq!(translation.assessment_services, ["ai_text"]);
        assert_eq!(mixed.verdict_authority, "practice_only");
        let picture = session.exercise_definition("image-vocabulary").unwrap().unwrap();
        assert_eq!(picture.responses.len(), 1);
        assert_eq!(picture.responses[0].role, "selected_ids");
        assert!(!picture.responses[0].optional);
        assert!(picture.interactions.iter().all(|interaction|
            interaction.response_role == "selected_ids" &&
            interaction.alternative_group.as_deref() == Some("selection_mode")));
        assert_eq!(entries[0].variants.len(), 5);
        let multiple_choice = session.exercise_definition("multiple-choice").unwrap().unwrap();
        assert_eq!(multiple_choice.variants.len(), 20);
        let media_variant = multiple_choice.variants.iter().find(|variant|
            variant.code == "audio-to-image").unwrap();
        assert_eq!(media_variant.stimuli[0].role, "prompt");
        assert_eq!(media_variant.stimuli[0].modality, "audio");
        assert_eq!(media_variant.stimuli[1].role, "options");
        assert_eq!(media_variant.stimuli[1].modality, "image");
        assert!(session.exercise_definition("test-exercise").unwrap().is_none());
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
