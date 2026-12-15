use std::path::Path;
use std::{error::Error, fs};

use sha2::{Digest, Sha256};
use zipeek_db::native::Parameters;
use zipeek_db_gen::{
    artifact::{ArtifactError, ArtifactReport, generate, read_snapshot, verify_database},
    database,
    schema::{SCHEMA_SQL, create_schema},
};

#[path = "support/artifact_fixture.rs"]
mod artifact_fixture;

use artifact_fixture::Fixture;

#[test]
fn snapshot_preserves_empty_and_populated_lexical_index_inventories() -> Result<(), Box<dyn Error>> {
    let database = database::GeneratorDatabase::open()?;
    create_schema(database.connection())?;
    let session = database.session();
    let empty = read_snapshot(database.connection())?;
    assert!(empty.indexes.is_empty());
    session.execute("CREATE INDEX snapshot_lexical_index ON lexical_entries (simplified)")?;
    let indexed = read_snapshot(database.connection())?;
    assert_eq!(indexed.indexes.len(), 1);
    assert!(indexed.indexes[0].contains("snapshot_lexical_index"));
    assert_ne!(indexed, empty);
    session.execute("DROP INDEX snapshot_lexical_index")?;
    assert_eq!(read_snapshot(database.connection())?, empty);
    Ok(())
}

#[tokio::test]
async fn independent_exports_have_identical_logical_content_schema_ids_and_diagnostics()
-> Result<(), Box<dyn Error>> {
    let fixture = Fixture::new()?;
    let manifest = fixture.manifest(false)?;
    let first = generate(
        &manifest,
        &fixture.dictionary(false)?,
        &fixture.directory("first"),
    )
    .await?;
    let second = generate(
        &manifest,
        &fixture.dictionary(false)?,
        &fixture.directory("second"),
    )
    .await?;
    assert_eq!(
        first.rows,
        include_str!("fixtures/canonical-regression.jsonl")
            .lines()
            .count()
    );
    assert_eq!(first.proverb_count, 0);
    assert_eq!(first.stroke_reference_count, 1);
    assert_eq!(first.decomposition_record_count, 4);
    assert_eq!(first.decomposition_component_count, 7);
    assert_eq!(first.build_hanzi_character_count, 4);
    assert_eq!(
        verify_database(&fixture.directory("first/hanzi.duckdb"))?
            .search_documents
            .len(),
        first.rows
    );
    assert_eq!(
        verify_database(&fixture.directory("first/hanzi.duckdb"))?
            .search_keys
            .len(),
        first.rows + 3
    );
    assert_eq!(first.identity_candidates, first.rows);
    assert!(first.character_occurrences >= first.rows);
    assert!(first.character_reading_count > 0);
    assert_eq!(first.logical_sha256, second.logical_sha256);
    assert_eq!(first.diagnostics_sha256, second.diagnostics_sha256);
    assert_eq!(first.columns, second.columns);
    assert_eq!(first.constraints, second.constraints);
    assert_eq!(first.indexes, second.indexes);
    assert_eq!(
        verify_database(&fixture.directory("first/hanzi.duckdb"))?,
        verify_database(&fixture.directory("second/hanzi.duckdb"))?
    );
    assert_eq!(
        fs::read(fixture.directory("first/hanzi.diagnostics.json"))?,
        fs::read(fixture.directory("second/hanzi.diagnostics.json"))?
    );
    let schema = SCHEMA_SQL;
    let mut expected_tables: Vec<_> = schema
        .split("CREATE TABLE ")
        .skip(1)
        .map(|statement| statement.split('(').next().unwrap().trim().to_owned())
        .collect();
    expected_tables.sort();
    assert_eq!(first.tables, expected_tables);
    let snapshot = verify_database(&fixture.directory("first/hanzi.duckdb"))?;
    assert_eq!(snapshot.world["material_sets"].len(), 112);
    assert_eq!(snapshot.world["pinyin_items"].len(), 12);
    assert_eq!(snapshot.world["pinyin_examples"].len(), 48);
    assert_eq!(snapshot.world["grammar_teaching"].len(), 550);
    let canonical = database::GeneratorDatabase::open()?;
    create_schema(canonical.connection())?;
    let canonical = read_snapshot(canonical.connection())?;
    assert_eq!(first.columns.len(), 14);
    assert_eq!(first.columns, canonical.columns);
    assert_eq!(first.constraints, canonical.constraints);
    assert!(first.indexes.is_empty());
    assert_eq!(first.engine, "v2.0.0");
    assert_eq!(first.storage_compatibility, "v2.0.0");
    for file in &first.files {
        let bytes = fs::read(fixture.directory("first").join(&file.path))?;
        assert_eq!(bytes.len(), file.size_bytes);
        assert_eq!(hex::encode(Sha256::digest(&bytes)), file.sha256);
    }
    let saved: ArtifactReport =
        serde_json::from_slice(&fs::read(fixture.directory("first/hanzi.manifest.json"))?)?;
    assert_eq!(saved, first);
    assert_eq!(
        fs::read(fixture.directory("first/INPUTS.toml"))?,
        fs::read(&manifest)?
    );
    Ok(())
}

#[tokio::test]
async fn existing_output_is_preserved_and_failed_preparation_leaves_no_published_directory()
-> Result<(), Box<dyn Error>> {
    let fixture = Fixture::new()?;
    let output = fixture.directory("existing");
    fs::create_dir(&output)?;
    fs::write(output.join("keep.txt"), "preserve me")?;
    assert!(matches!(
        generate(
            &fixture.manifest(false)?,
            &fixture.dictionary(false)?,
            &output
        )
        .await,
        Err(ArtifactError::ExistingOutput { .. })
    ));
    assert_eq!(fs::read_to_string(output.join("keep.txt"))?, "preserve me");
    let fresh = fixture.directory("first");
    assert!(
        generate(
            &fixture.directory("missing.toml"),
            &fixture.dictionary(false)?,
            &fresh
        )
        .await
        .is_err()
    );
    assert!(!fresh.exists());
    assert!(output.exists());
    Ok(())
}

#[tokio::test]
async fn quoted_output_paths_are_sql_literals_and_missing_databases_are_not_created()
-> Result<(), Box<dyn Error>> {
    let fixture = Fixture::new()?;
    let output = fixture.directory("quoted'output");
    generate(
        &fixture.manifest(false)?,
        &fixture.dictionary(false)?,
        &output,
    )
    .await?;
    assert_eq!(
        verify_database(&output.join("hanzi.duckdb"))?.rows.len(),
        include_str!("fixtures/canonical-regression.jsonl")
            .lines()
            .count()
    );
    let missing = fixture.directory("absent.duckdb");
    assert!(verify_database(&missing).is_err());
    assert!(!missing.exists());
    Ok(())
}

#[tokio::test]
async fn read_only_attachment_rejects_mutation_without_changing_rows() -> Result<(), Box<dyn Error>>
{
    let fixture = Fixture::new()?;
    let output = fixture.directory("first");
    generate(
        &fixture.manifest(false)?,
        &fixture.dictionary(false)?,
        &output,
    )
    .await?;
    let file = output.join("hanzi.duckdb");
    let before = verify_database(&file)?;
    let database = database::GeneratorDatabase::open()?;
    database.connection().execute(
        format!(
            "ATTACH '{}' AS saved (READ_ONLY)",
            file.to_str()
                .ok_or("non-UTF-8 fixture path")?
                .replace('\\', "/")
                .replace('\'', "''")
        ),
        Parameters::None,
    )?;
    let error = database
        .connection()
        .execute("DELETE FROM saved.lexical_entries", Parameters::None)
        .unwrap_err();
    assert!(error.to_string().to_lowercase().contains("read-only"));
    database
        .connection()
        .execute("DETACH saved", Parameters::None)?;
    assert_eq!(before, verify_database(&file)?);
    Ok(())
}

#[tokio::test]
async fn empty_dictionary_keeps_complete_schema_and_produces_valid_checksums()
-> Result<(), Box<dyn Error>> {
    let fixture = Fixture::new()?;
    let manifest = fixture.manifest(true)?;
    let report = generate(
        &manifest,
        &fixture.dictionary(true)?,
        &fixture.directory("empty"),
    )
    .await?;
    assert_eq!(report.rows, 0);
    assert_eq!(report.diagnostics, 0);
    let snapshot = verify_database(&fixture.directory("empty/hanzi.duckdb"))?;
    assert!(snapshot.rows.is_empty());
    assert!(snapshot.word_summaries.is_empty());
    assert!(snapshot.word_english_glosses.is_empty());
    assert!(snapshot.search_documents.is_empty());
    assert!(snapshot.search_keys.is_empty());
    let canonical = database::GeneratorDatabase::open()?;
    create_schema(canonical.connection())?;
    let canonical = read_snapshot(canonical.connection())?;
    assert_eq!(snapshot.columns.len(), 14);
    assert_eq!(snapshot.columns, canonical.columns);
    assert_eq!(snapshot.constraints, canonical.constraints);
    assert!(snapshot.indexes.is_empty());
    Ok(())
}

#[test]
fn character_readings_participate_in_bundle_snapshot_and_manifest() -> Result<(), Box<dyn Error>> {
    let sql = SCHEMA_SQL;
    assert!(sql.contains("CREATE TABLE character_readings"));
    assert!(sql.contains("PRIMARY KEY (character, pinyin_numeric)"));
    let queries = include_str!("../src/artifact/queries.rs");
    assert!(queries.contains("FROM character_readings"));
    assert!(queries.contains("ORDER BY character, pinyin_numeric"));
    Ok(())
}

#[tokio::test]
async fn incomplete_fixture_cannot_bypass_required_sources() -> Result<(), Box<dyn Error>> {
    let fixture = Fixture::new()?;
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/fallback/MANIFEST.toml");
    let prepared = zipeek_db_gen::prepare(&path)?;
    let error = zipeek_db_gen::import_primary(&prepared, &fixture.dictionary(false)?)
        .await
        .expect_err("missing reference catalogues must fail");
    assert!(error.to_string().contains("vocabulary-categories"));
    Ok(())
}
