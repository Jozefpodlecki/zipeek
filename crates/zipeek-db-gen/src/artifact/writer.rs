use super::fts::create;
use super::fts::verify;
use super::snapshot::query_strings;
use crate::artifact::queries;
use crate::lexical;
use std::time::Instant;

use crate::database::Transaction;
use std::path::Path;

use zipeek_db::{dictionary::*, native::Connection};

use crate::{database::*, import_primary, prepare, schema::create_schema, search};

use super::{
    ArtifactError, ArtifactReport, LogicalSnapshot, files, read_snapshot,
    report::ArtifactReportOptions, sql::sql_path,
};

pub async fn generate(
    manifest: &Path,
    dictionary: &Path,
    output: &Path,
) -> Result<ArtifactReport, ArtifactError> {
    let mut stage = files::StagedArtifact::create(output)?;
    let report = build(manifest, dictionary, stage.path()).await?;
    stage.publish()?;
    Ok(report)
}

async fn build(
    manifest: &Path,
    dictionary: &Path,
    directory: &Path,
) -> Result<ArtifactReport, ArtifactError> {
    tracing::info!("Verifying inputs and preparing in-memory dictionary");
    let prepared = prepare(manifest)?;
    let imported = import_primary(&prepared, dictionary).await?;
    tracing::info!(
        words = imported.entries,
        senses = imported.senses,
        pending = imported.pending,
        "Curated lexical import complete"
    );
    tracing::info!("Building dictionary search documents and normalized keys");
    search::populate(prepared.database().connection())?;
    tracing::info!("Capturing in-memory dictionary snapshot");
    let expected = read_snapshot(prepared.database().connection())?;
    let file = directory.join("hanzi.duckdb");
    let connection = prepared.database().connection();
    let session = DatabaseSession::new(connection);
    session.execute(&format!(
        "ATTACH {} AS artifact (STORAGE_VERSION 'v2.0.0', BLOCK_SIZE 262144)",
        sql_path(&file)?
    ))?;
    session.execute("USE artifact")?;
    create_schema(connection)?;
    tracing::info!("Bulk copying dictionary tables to artifact");
    copy_dictionary_tables(connection)?;
    tracing::info!("Comparing artifact snapshot with in-memory dictionary");
    if read_snapshot(connection)? != expected {
        return Err(ArtifactError::LogicalMismatch { stage: "writing" });
    }
    tracing::info!("Building full-text search index");
    let started = Instant::now();
    create(connection)?;
    tracing::info!(
        elapsed_ms = started.elapsed().as_millis() as u64,
        "Full-text search index completed"
    );
    tracing::info!("Checkpointing artifact database");
    session.execute("CHECKPOINT")?;
    session.execute("USE memory")?;
    session.execute("DETACH artifact")?;
    tracing::info!("Verifying artifact after read-only reopening");
    if verify_database(&file)? != expected {
        return Err(ArtifactError::LogicalMismatch {
            stage: "read-only reopening",
        });
    }
    ArtifactReport::new(ArtifactReportOptions {
        directory,
        prepared: &prepared,
        imported: &imported,
        snapshot: &expected,
    })
}

pub fn verify_database(path: &Path) -> Result<LogicalSnapshot, ArtifactError> {
    let database = GeneratorDatabase::open()?;
    let session = DatabaseSession::from_database(&database);
    let connection = session.connection();
    session.execute(&format!(
        "ATTACH {} AS artifact (READ_ONLY)",
        sql_path(path)?
    ))?;
    session.execute("USE artifact")?;
    for validation in [
        DictionarySchema::structure_query(),
        DictionarySchema::version_query(),
        DictionarySchema::language_query(),
        DictionarySchema::learning_target_query(),
        DictionarySchema::graphic_structure_query(),
    ] {
        let query = format!("SELECT CAST(mismatches AS BIGINT) FROM ({validation}) AS contract");
        let mismatches = search::count(connection, &query)?;
        let mismatches =
            u32::try_from(mismatches).map_err(|_| DictionarySchemaError::MissingResult)?;
        DictionarySchema::validate(mismatches)?;
    }
    let snapshot = read_snapshot(connection)?;
    search::verify(connection)?;
    verify(connection)?;
    session.execute("USE memory")?;
    session.execute("DETACH artifact")?;
    Ok(snapshot)
}

const BULK_COPY_TABLES: &[&str] = &[
    "lexical_entries",
    "grammar_categories",
    "grammar_patterns",
    "grammar_pattern_categories",
    "data_sources",
    "graphic_units",
    "graphic_unit_types",
    "graphic_unit_representations",
    "lexical_graphic_units",
    "graphic_relation_types",
    "graphic_unit_relations",
    "graphic_layout_operators",
    "graphic_component_roles",
    "graphic_decompositions",
    "graphic_decomposition_members",
    "hanzi_build_layouts",
    "graphic_glyphs",
    "graphic_strokes",
    "graphic_handwriting_selections",
    "graphic_indexing_schemes",
    "graphic_index_categories",
    "graphic_index_category_forms",
    "graphic_index_assignments",
    "graphic_stroke_counts",
    "character_readings",
    "pinyin_syllable_candidates",
    "word_summaries",
    "word_english_glosses",
    "word_search_documents",
    "word_search_keys",
    "word_characters",
    "ambient_characters",
    "parts_of_speech",
];

fn copy_dictionary_tables(connection: &Connection) -> Result<(), ArtifactError> {
    let mut transaction = DatabaseSession::new(connection)
        .transaction()
        .map_err(|source| ArtifactError::Query {
            query: "BEGIN TRANSACTION".to_owned(),
            source,
        })?;
    let result = (|| -> Result<(), ArtifactError> {
        // Copy parents before children to satisfy the self-referential FK.
        // The source of truth is the actual imported dictionary, not compiled IDs.
        let levels = query_strings(connection, queries::CATEGORY_COPY_LEVELS, false)?;
        for ids in levels {
            transaction.execute(&format!(
                "INSERT INTO artifact.categories SELECT * FROM memory.categories WHERE id IN ({ids})"
            ))?;
        }
        BULK_COPY_TABLES
            .iter()
            .chain(lexical::TABLES.iter())
            .chain(queries::GRAMMAR_DETAIL_TABLES.iter().map(|(table, _)| table))
            .chain(queries::EXERCISE_TABLES.iter().map(|(table, _)| table))
            .chain([&"character_gloss_candidates"])
            .chain(queries::WORLD_TABLES.iter().map(|(table, _)| table))
            .try_for_each(|table| {
                tracing::info!(table = *table, "Copying dictionary table");
                let started = Instant::now();
                transaction.execute(&format!(
                    "INSERT INTO artifact.{table} SELECT * FROM memory.{table}"
                ))?;
                tracing::info!(
                    table = *table,
                    elapsed_ms = started.elapsed().as_millis() as u64,
                    "Dictionary table copy completed"
                );
                Ok(())
            })
    })();
    match result {
        Ok(()) => {
            tracing::info!("Committing artifact table copy");
            let started = Instant::now();
            match transaction.commit() {
                Ok(()) => {
                    tracing::info!(
                        elapsed_ms = started.elapsed().as_millis() as u64,
                        "Artifact table copy committed"
                    );
                    Ok(())
                }
                Err(source) => rollback_copy(
                    &mut transaction,
                    ArtifactError::Query {
                        query: "COMMIT".to_owned(),
                        source,
                    },
                ),
            }
        }
        Err(original) => rollback_copy(&mut transaction, original),
    }
}

fn rollback_copy(
    transaction: &mut Transaction<'_>,
    original: ArtifactError,
) -> Result<(), ArtifactError> {
    match transaction.rollback() {
        Ok(()) => Err(original),
        Err(rollback) => Err(ArtifactError::Rollback {
            original: Box::new(original),
            rollback,
        }),
    }
}

#[cfg(test)]
mod tests {
    use crate::artifact::queries;
    use crate::lexical;
    use crate::reference_data;

    use std::collections::HashSet;
    use std::{
        env::temp_dir,
        error::Error,
        fs,
        process::id,
        time::{SystemTime, UNIX_EPOCH},
    };
    use zipeek_db::dictionary::SCHEMA_SQL;
    use zipeek_db::native::Parameters;

    use super::*;

    #[test]
    fn proverbs_and_attribution_survive_bulk_export_and_read_only_reopening()
    -> Result<(), Box<dyn Error>> {
        let nonce = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let file = temp_dir().join(format!("zipeek-proverbs-export-{}-{nonce}.duckdb", id()));
        let result = (|| -> Result<(), Box<dyn Error>> {
            let database = GeneratorDatabase::open()?;
            let connection = database.connection();
            let session = DatabaseSession::new(connection);
            create_schema(connection)?;
            // A different, sparse catalogue comes from its own manifest on disk.
            // Children precede parents in the CSV, and no IDs occur in production.
            let manifest = Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("tests/fixtures/category-catalogue/MANIFEST.toml");
            let inputs = zipeek_assets::inputs::verify(&manifest)?;
            let imported = reference_data::import_reference_data(connection, &inputs)?;
            assert_eq!(imported.categories, 4);
            assert_eq!(imported.root_categories, 2);
            assert_eq!(
                query_strings(connection, queries::CATEGORY_COPY_LEVELS, false)?,
                ["90000,92000", "80000", "100001"]
            );
            session.execute("INSERT INTO data_sources VALUES ('test','Supplied source','1',repeat('0',64),'test','test')")?;
            session.execute(
                "INSERT INTO lexical_entries (id,simplified,traditional,pinyin,pinyin_numeric,kind,review_status,hanzi_count,character_count) VALUES (1,'水有源头','水有源頭','shuǐ yǒu yuán tóu','shui3 you3 yuan2 tou2','proverb','reviewed',4,4)",
            )?;
            session.execute("INSERT INTO lexical_senses (id,entry_id,sense_order,definition) VALUES (1,1,1,'Rivers have sources.')")?;
            session.execute("INSERT INTO example_sentences VALUES (1,'水有源头。','水有源頭。','Synthetic fixture sentence.','shui3 you3 yuan2 tou2','source_attested',NULL,NULL,'reviewed')")?;
            session.execute("INSERT INTO lexical_source_snapshots VALUES (1,'proverbs','fixture.csv',repeat('0',64),'Synthetic fixture','Fixture',NULL,1,'approved')")?;
            session.execute("INSERT INTO example_sentence_sources VALUES (1,1,1,1,'Synthetic source fixture only')")?;
            session.execute("INSERT INTO entry_example_sentences VALUES (1,1,1,1,1)")?;
            session.execute("INSERT INTO visual_representation_kinds VALUES (4,'scene')")?;
            session.execute("INSERT INTO visual_interpretation_types VALUES (2,'contextual')")?;
            session.execute("INSERT INTO visual_assessment_outcomes VALUES (1,'representable')")?;
            session.execute("INSERT INTO visual_methodologies VALUES ('fixture',3,'Synthetic snapshot fixture',240,400,16,5,'fixture',repeat('0',64))")?;
            session.execute("INSERT INTO visual_methodology_kinds VALUES ('fixture',3,4,'Scene')")?;
            session.execute("INSERT INTO visual_families VALUES (repeat('1',64),'River scene','river scene','A river landscape','editorial',NULL,NULL,NULL,'reviewed')")?;
            session.execute("INSERT INTO visual_family_aliases VALUES ('river landscape',repeat('1',64),'River landscape')")?;
            session.execute("INSERT INTO visual_representations VALUES (repeat('2',64),4,'A river flowing from a mountain','editorial',NULL,NULL,NULL,'reviewed')")?;
            session.execute("INSERT INTO visual_family_members VALUES (repeat('2',64),repeat('1',64))")?;
            session.execute("INSERT INTO visual_assessments VALUES ('fixture',3,1,1,1,'Synthetic fixture',repeat('3',64),true,'editorial',NULL,NULL,NULL,'reviewed')")?;
            session.execute("INSERT INTO visual_assessment_representations VALUES ('fixture',3,1,repeat('2',64),2,'Synthetic fixture',1,'reviewed')")?;
            session.execute("INSERT INTO graphic_units VALUES ('⺀')")?;
            session.execute("INSERT INTO graphic_unit_representations VALUES ('⺀', 1, '⺀', 11904)")?;
            session.execute("INSERT INTO graphic_glyphs (id,unit_id,source_id,source_key,stroke_count) VALUES ('test:⺀','⺀','test','⺀',1)")?;
            session.execute("INSERT INTO graphic_strokes VALUES ('test:⺀', 1, '\"M 0 0\"', '[[0,0],[1,1]]')")?;
            session.execute("INSERT INTO graphic_handwriting_selections VALUES ('⺀','test:⺀')")?;
            search::populate(connection)?;
            let expected = read_snapshot(connection)?;
            assert_eq!(expected.word_summaries.len(), 1);
            assert_eq!(expected.categories.len(), 4);
            assert_eq!(expected.exercises["exercise_definitions"].len(), 22);
            assert_eq!(expected.exercises["exercise_preparations"].len(), 26);
            assert_eq!(expected.exercises["exercise_interactions"].len(), 24);
            assert_eq!(expected.exercises["exercise_responses"].len(), 23);
            assert_eq!(expected.exercises["exercise_variants"].len(), 25);
            assert_eq!(expected.exercises["exercise_variant_stimuli"].len(), 50);
            assert_eq!(expected.exercises["exercise_parameter_types"].len(), 3);
            assert_eq!(expected.exercises["exercise_parameters"].len(), 58);
            assert_eq!(expected.exercises["exercise_parameter_groups"].len(), 24);
            assert_eq!(expected.exercises["exercise_parameter_bindings"].len(), 76);
            assert_eq!(expected.exercises["exercise_parameter_options"].len(), 241);
            assert_eq!(expected.exercises["exercise_parameter_exclusions"].len(), 6);
            assert_eq!(expected.exercises["exercise_parameter_visibility"].len(), 5);
            assert_eq!(expected.exercises["exercise_presets"].len(), 3);
            assert_eq!(expected.exercises["exercise_preset_values"].len(), 4);
            assert_eq!(expected.lexical["example_sentences"].len(), 1);
            assert_eq!(expected.lexical["example_sentence_sources"].len(), 1);
            assert_eq!(expected.lexical["entry_example_sentences"].len(), 1);
            for &table in lexical::TABLES.iter().filter(|name| name.starts_with("visual_")) {
                assert_eq!(expected.lexical[table].len(), 1, "{table}");
            }
            session.execute(&format!("ATTACH {} AS artifact", sql_path(&file)?))?;
            session.execute("USE artifact")?;
            create_schema(connection)?;
            copy_dictionary_tables(connection)?;
            assert_eq!(read_snapshot(connection)?, expected);
            session.execute("CHECKPOINT")?;
            session.execute("USE memory")?;
            session.execute("DETACH artifact")?;
            session.execute(&format!(
                "ATTACH {} AS artifact (READ_ONLY)",
                sql_path(&file)?
            ))?;
            session.execute("USE artifact")?;
            assert_eq!(read_snapshot(connection)?, expected);
            session.execute("USE memory")?;
            session.execute("DETACH artifact")?;
            connection.execute(
                "UPDATE lexical_senses SET definition = 'Changed meaning.' WHERE id=1",
                Parameters::None,
            )?;
            assert_ne!(read_snapshot(connection)?, expected);
            Ok(())
        })();
        if file.exists() {
            fs::remove_file(&file)?;
        }
        result
    }

    #[test]
    fn bulk_copy_includes_all_regular_tables_in_dependency_order() {
        assert_eq!(BULK_COPY_TABLES[0], "lexical_entries");
        assert!(
            BULK_COPY_TABLES
                .iter()
                .position(|name| *name == "graphic_units")
                < BULK_COPY_TABLES
                    .iter()
                    .position(|name| *name == "word_characters")
        );
        let mut seen = HashSet::new();
        let tables: Vec<_> = BULK_COPY_TABLES
            .iter()
            .chain(lexical::TABLES.iter())
            .chain(queries::GRAMMAR_DETAIL_TABLES.iter().map(|(table, _)| table))
            .chain(queries::EXERCISE_TABLES.iter().map(|(table, _)| table))
            .chain([&"character_gloss_candidates"])
            .chain(queries::WORLD_TABLES.iter().map(|(table, _)| table))
            .collect();
        for table in &tables {
            assert!(seen.insert(table), "table copied twice: {table}");
        }
        let schema = SCHEMA_SQL;
        for definition in schema.split("CREATE TABLE ").skip(1) {
            let (table, rest) = definition.split_once('(').expect("table definition");
            let table = table.trim();
            let body = rest.split_once(';').expect("table terminator").0;
            if let Some(child_position) = tables.iter().position(|name| **name == table) {
                for foreign_key in body.split("REFERENCES ").skip(1) {
                    let parent = foreign_key
                        .split(|character: char| {
                            !character.is_ascii_alphanumeric() && character != '_'
                        })
                        .next()
                        .expect("foreign key parent");
                    if let Some(parent_position) = tables.iter().position(|name| **name == parent) {
                        assert!(
                            parent_position < child_position,
                            "{table} copied before its referenced parent {parent}"
                        );
                    }
                }
            }
        }
        assert!(BULK_COPY_TABLES.contains(&"parts_of_speech"));
        assert!(!BULK_COPY_TABLES.contains(&"categories"));
    }
}
