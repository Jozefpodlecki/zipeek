use zipeek_db_gen::prepare;

use std::error::Error as StdError;
use std::path::Path;
use zipeek_db::native::{Connection, Parameters};
use zipeek_db_gen::{database::GeneratorDatabase, schema::create_schema};

fn scalar(connection: &Connection, query: &str) -> Result<String, Box<dyn StdError>> {
    let mut result = connection.query(query, Parameters::None)?;
    let chunk = result.next_chunk()?.ok_or("missing result chunk")?;
    let reader = chunk.get_vector_at::<String>(0)?.reader()?;
    Ok(reader
        .iter()
        .next()
        .flatten()
        .ok_or("missing value")?
        .to_owned())
}

fn fixture() -> Result<GeneratorDatabase, Box<dyn StdError>> {
    let database = GeneratorDatabase::open()?;
    create_schema(database.connection())?;
    database.session().execute_batch(
        "fixtures/words.sql",
        include_str!("fixtures/words.sql"),
    )?;
    Ok(database)
}

#[test]
fn schema_has_exact_columns_types_nullability_and_no_legacy_indexes()
-> Result<(), Box<dyn StdError>> {
    let database = fixture()?;
    let connection = database.connection();
    assert_eq!(
        scalar(
            connection,
            "SELECT string_agg(column_name || ':' || data_type || ':' || is_nullable, ',' ORDER BY ordinal_position) FROM information_schema.columns WHERE table_name = 'lexical_entries'"
        )?,
        "id:UINTEGER:NO,simplified:VARCHAR:NO,traditional:VARCHAR:NO,pinyin:VARCHAR:NO,pinyin_numeric:VARCHAR:NO,frequency_rank:UINTEGER:YES,kind:VARCHAR:NO,expression_subtype:VARCHAR:YES,literal_gloss:VARCHAR:YES,origin:VARCHAR:YES,story:VARCHAR:YES,review_status:VARCHAR:NO,hanzi_count:USMALLINT:NO,character_count:USMALLINT:NO"
    );
    assert_eq!(
        scalar(
            connection,
            "SELECT count(*)::VARCHAR FROM duckdb_indexes() WHERE table_name = 'lexical_entries'"
        )?,
        "0"
    );
    assert_eq!(
        scalar(
            connection,
            "SELECT string_agg(constraint_type, ',' ORDER BY constraint_type) FROM duckdb_constraints() WHERE table_name = 'lexical_entries' AND constraint_type <> 'NOT NULL'"
        )?,
        "CHECK,CHECK,CHECK,PRIMARY KEY"
    );
    Ok(())
}

#[test]
fn required_fields_and_primary_key_are_enforced() -> Result<(), Box<dyn StdError>> {
    let database = fixture()?;
    for query in [
        "INSERT INTO lexical_entries (id,simplified,traditional,pinyin,pinyin_numeric,kind,review_status,hanzi_count,character_count) VALUES (1,'另','另','lìng','ling4','word','reviewed',1,1)",
        "INSERT INTO lexical_entries (id,simplified,traditional,pinyin,pinyin_numeric,kind,review_status,hanzi_count,character_count) VALUES (NULL,'另','另','lìng','ling4','word','reviewed',1,1)",
        "INSERT INTO lexical_entries (id,simplified,traditional,pinyin,pinyin_numeric,kind,review_status,hanzi_count,character_count) VALUES (5,NULL,'另','lìng','ling4','word','reviewed',1,1)",
        "INSERT INTO lexical_entries (id,simplified,traditional,pinyin,pinyin_numeric,kind,review_status,hanzi_count,character_count) VALUES (5,'另','另',NULL,'ling4','word','reviewed',1,1)",
    ] {
        assert!(
            database
                .connection()
                .execute(query, Parameters::None)
                .is_err(),
            "accepted: {query}"
        );
    }
    assert_eq!(
        scalar(
            database.connection(),
            "SELECT count(*)::VARCHAR FROM lexical_entries"
        )?,
        "4"
    );
    Ok(())
}

#[test]
fn source_text_independent_memberships_and_missing_metadata_survive_sql_storage()
-> Result<(), Box<dyn StdError>> {
    let database = fixture()?;
    let connection = database.connection();
    assert_eq!(
        scalar(
            connection,
            "SELECT simplified || ':' || traditional || ':' || pinyin || ':' || pinyin_numeric FROM lexical_entries WHERE id = 1"
        )?,
        "学习:學習:xué xí:xue2 xi2"
    );
    assert_eq!(
        scalar(
            connection,
            "SELECT count(*)::VARCHAR FROM lexical_entries WHERE simplified = '行'"
        )?,
        "2"
    );
    assert_eq!(
        scalar(
            connection,
            "SELECT count(*)::VARCHAR FROM lexical_entry_proficiency_projection WHERE id = 2 AND traditional = '行' AND hsk2_level IS NULL AND hsk3_level = 7 AND frequency_rank IS NULL"
        )?,
        "1"
    );
    assert_eq!(
        scalar(
            connection,
            "SELECT count(*)::VARCHAR FROM lexical_entry_proficiency_projection WHERE id = 3 AND hsk2_level = 3 AND hsk3_level IS NULL"
        )?,
        "1"
    );
    assert_eq!(
        scalar(
            connection,
            "SELECT pinyin || ':' || pinyin_numeric FROM lexical_entries WHERE id = 4"
        )?,
        "nǚ:nü3"
    );
    Ok(())
}

#[test]
fn preparation_includes_the_empty_words_schema() -> Result<(), Box<dyn StdError>> {
    let manifest =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/inputs/MANIFEST.toml");
    let prepared = prepare(&manifest)?;
    assert_eq!(
        scalar(
            prepared.database().connection(),
            "SELECT count(*)::VARCHAR FROM lexical_entries"
        )?,
        "0"
    );
    Ok(())
}

#[test]
fn invalid_lexical_sense_and_character_position_are_rejected() -> Result<(), Box<dyn StdError>> {
    let database = fixture()?;
    let connection = database.connection();
    assert!(
        connection
            .execute(
                "INSERT INTO lexical_senses (id,entry_id,sense_order) VALUES (1,999,1)",
                Parameters::None,
            )
            .is_err()
    );
    assert!(connection.execute(
        "INSERT INTO word_characters (word_id, character_position, character) VALUES (1, 0, '学')",
        Parameters::None,
    ).is_err());
    Ok(())
}

#[test]
fn distinct_polyphonic_character_readings_are_supported_by_schema() -> Result<(), Box<dyn StdError>>
{
    let database = GeneratorDatabase::open()?;
    let connection = database.connection();
    create_schema(connection)?;
    for reading in ["hang2", "xing2"] {
        connection.execute(
            "INSERT INTO character_readings (character, traditional, pinyin_numeric, source_line) VALUES ('行', '行', $1, 14)",
            Parameters::Positional(&[&reading]),
        )?;
    }
    assert!(connection.execute(
        "INSERT INTO character_readings (character, traditional, pinyin_numeric, source_line) VALUES ('行', '行', 'xing2', 15)",
        Parameters::None,
    ).is_err());
    Ok(())
}

#[test]
fn sense_qualifiers_reject_orphans_and_duplicates() -> Result<(), Box<dyn StdError>> {
    let database = fixture()?;
    let connection = database.connection();
    connection.execute(
        "INSERT INTO lexical_senses (id,entry_id,sense_order) VALUES (1,1,1)",
        Parameters::None,
    )?;
    connection.execute(
        "INSERT INTO lexical_sense_qualifiers VALUES (1,'literary')",
        Parameters::None,
    )?;
    for statement in [
        "INSERT INTO lexical_sense_qualifiers VALUES (999,'literary')",
        "INSERT INTO lexical_sense_qualifiers VALUES (1,'literary')",
    ] {
        assert!(
            connection.execute(statement, Parameters::None).is_err(),
            "accepted: {statement}"
        );
    }
    Ok(())
}

#[test]
fn proficiency_assignments_are_framework_scoped_and_preserve_form_membership()
-> Result<(), Box<dyn StdError>> {
    let database = fixture()?;
    let connection = database.connection();
    for sql in [
        "INSERT INTO proficiency_frameworks VALUES ('cefr','CEFR','companion-volume')",
        "INSERT INTO proficiency_levels VALUES ('cefr','A1','A1',1)",
        "INSERT INTO lexical_proficiency_assignments VALUES (1,'cefr','A1')",
        "INSERT INTO lexical_forms VALUES (1,1,'variant','學習','學習','xue2 xi2')",
        "INSERT INTO lexical_form_proficiency_assignments VALUES (1,1,'hsk2','3')",
    ] {
        connection.execute(sql, Parameters::None)?;
    }
    assert_eq!(scalar(connection, "SELECT CAST(hsk2_level AS VARCHAR) FROM lexical_entry_proficiency_projection WHERE id = 1")?, "1");
    assert_eq!(scalar(connection, "SELECT CAST(hsk2_level AS VARCHAR) FROM lexical_form_proficiency_projection WHERE entry_id = 1 AND form_order = 1")?, "3");
    assert_eq!(scalar(connection, "SELECT CAST(count(*) AS VARCHAR) FROM lexical_entry_proficiency_projection")?, "4");
    assert_eq!(scalar(connection, "SELECT CAST(hsk3_level AS VARCHAR) FROM lexical_entry_proficiency_projection WHERE id = 2")?, "7");
    for sql in [
        "INSERT INTO lexical_proficiency_assignments VALUES (99,'hsk2','1')",
        "INSERT INTO lexical_proficiency_assignments VALUES (2,'hsk2','7-9')",
        "INSERT INTO lexical_proficiency_assignments VALUES (1,'hsk2','2')",
        "INSERT INTO lexical_form_proficiency_assignments VALUES (2,1,'hsk2','1')",
    ] {
        assert!(connection.execute(sql, Parameters::None).is_err(), "Accepted {sql}");
    }
    Ok(())
}
