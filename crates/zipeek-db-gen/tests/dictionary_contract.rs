use std::error::Error;

use zipeek_db::{
    dictionary::{
        DICTIONARY_SCHEMA_VERSION, DictionarySchema, DictionarySchemaError, MeaningSelection,
        WordProjection, WordProjectionRow,
    },
    native::{Connection, DatabaseSession, GeneratorDatabase, Parameters},
};
use zipeek_db_gen::schema::create_schema;

fn mismatches(connection: &Connection, sql: &str) -> Result<u32, Box<dyn Error>> {
    let mut result = connection.query(sql, Parameters::None)?;
    let chunk = result.next_chunk()?.ok_or("Missing schema result")?;
    let vector = chunk.get_vector_at::<i32>(0)?;
    let reader = vector.reader()?;
    let count = reader
        .iter()
        .next()
        .flatten()
        .copied()
        .ok_or("Missing mismatch count")?;
    Ok(u32::try_from(count)?)
}

#[test]
fn generated_schema_matches_the_shared_contract() -> Result<(), Box<dyn Error>> {
    let database = GeneratorDatabase::open()?;
    let connection = database.connection();
    let session = DatabaseSession::new(connection);
    create_schema(connection)?;

    DictionarySchema::validate(mismatches(
        connection,
        &DictionarySchema::structure_query(),
    )?)?;
    DictionarySchema::validate(mismatches(connection, &DictionarySchema::version_query())?)?;

    session.execute(&format!(
        "UPDATE dictionary_schema SET version = {}",
        DICTIONARY_SCHEMA_VERSION + 1
    ))?;
    let count = mismatches(connection, &DictionarySchema::version_query())?;
    assert!(matches!(
        DictionarySchema::validate(count),
        Err(DictionarySchemaError::Incompatible { .. })
    ));

    session.execute("DROP VIEW category_ancestry")?;
    assert!(mismatches(connection, &DictionarySchema::structure_query())? > 0);
    Ok(())
}

#[test]
fn web_projection_decodes_the_generated_unsigned_and_nullable_fields() -> Result<(), Box<dyn Error>>
{
    let database = GeneratorDatabase::open()?;
    let connection = database.connection();
    let session = DatabaseSession::new(connection);
    create_schema(connection)?;
    session.execute(
        r#"INSERT INTO lexical_entries (
    id, simplified, traditional, pinyin, pinyin_numeric,
    hsk3_level, frequency_rank, kind, review_status, hanzi_count, character_count
) VALUES (1, '学', '學', 'xué', 'xue2', 2, 9, 'word', 'reviewed', 1, 1)"#,
    )?;
    session.execute(
        "INSERT INTO lexical_senses (id, entry_id, sense_order, definition) VALUES (1, 1, 1, 'study')",
    )?;
    let projection = WordProjection::select(
        "SELECT * FROM lexical_entries ORDER BY id",
        MeaningSelection::All,
    );
    let query = format!("SELECT to_json(row_value)::VARCHAR FROM ({projection}) AS row_value");
    let mut result = connection.query(&query, Parameters::None)?;
    let chunk = result.next_chunk()?.ok_or("Missing projection result")?;
    let vector = chunk.get_vector_at::<String>(0)?;
    let reader = vector.reader()?;
    let json = reader
        .iter()
        .next()
        .flatten()
        .ok_or("Missing projection row")?;
    let row: WordProjectionRow = serde_json::from_str(json)?;
    assert_eq!(row.id, 1);
    assert_eq!(row.traditional, "學");
    assert_eq!(row.pinyin_numeric, "xue2");
    assert_eq!(row.hsk2_level, None);
    assert_eq!(row.hsk3_level, Some(2));
    assert_eq!(row.frequency, Some(9));
    assert_eq!(row.english.as_deref(), Some("study"));
    assert_eq!(row.part_of_speech, None);
    Ok(())
}
