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
    assert_eq!(row.kind, "word");
    assert_eq!(row.hsk2_level, None);
    assert_eq!(row.hsk3_level, Some(2));
    assert_eq!(row.frequency, Some(9));
    assert_eq!(row.english.as_deref(), Some("study"));
    assert_eq!(row.part_of_speech, None);
    Ok(())
}

#[path = "../../zipeek-web/src/dictionary/repository/detail_sql.rs"]
mod detail_sql;

fn json_rows(
    connection: &Connection,
    sql: &str,
    parameters: Parameters<'_>,
) -> Result<Vec<serde_json::Value>, Box<dyn Error>> {
    let query = format!("SELECT to_json(row_value)::VARCHAR FROM ({sql}) AS row_value");
    let mut result = connection.query(&query, parameters)?;
    let mut rows = Vec::new();
    while let Some(chunk) = result.next_chunk()? {
        let vector = chunk.get_vector_at::<String>(0)?;
        for value in vector.reader()?.iter() {
            rows.push(serde_json::from_str(
                value.ok_or("Null detail projection")?,
            )?);
        }
    }
    Ok(rows)
}

#[test]
fn detail_metadata_preserves_grammar_roles_and_both_relation_directions_and_senses()
-> Result<(), Box<dyn Error>> {
    let database = GeneratorDatabase::open()?;
    let connection = database.connection();
    let session = DatabaseSession::new(connection);
    create_schema(connection)?;
    session.execute("INSERT INTO lexical_entries (id, simplified, traditional, pinyin, pinyin_numeric, kind, review_status, hanzi_count, character_count) VALUES (1, '\u{5728}', '\u{5728}', 'z\u{e0}i', 'zai4', 'word', 'reviewed', 1, 1), (2, '\u{6709}', '\u{6709}', 'y\u{1d2}u', 'you3', 'word', 'reviewed', 1, 1), (3, '\u{662f}', '\u{662f}', 'sh\u{ec}', 'shi4', 'word', 'reviewed', 1, 1)")?;
    session.execute("INSERT INTO lexical_senses (id, entry_id, sense_order) VALUES (11,1,1),(12,1,2),(21,2,1),(22,2,2),(31,3,1)")?;
    session.execute("INSERT INTO grammar_categories VALUES (1,'Fixture','Fixture')")?;
    session.execute(
        "INSERT INTO grammar_patterns (id,label,pinyin,explanation,provenance) VALUES (9,'\u{5728}',NULL,'Fixture explanation','Fixture')",
    )?;
    session.execute("INSERT INTO grammar_pattern_categories VALUES (9,1)")?;
    session.execute(
        "INSERT INTO lexical_grammar_links VALUES (12,9,'construction','Sense two only')",
    )?;
    session.execute("INSERT INTO lexical_relations VALUES (1,NULL,1,'see_also',2,NULL),(1,12,2,'related_term',2,22),(3,31,1,'antonym',1,11)")?;
    let grammar = json_rows(
        connection,
        detail_sql::GRAMMAR_LINKS,
        Parameters::Positional(&[&1_i32]),
    )?;
    assert_eq!(grammar.len(), 1);
    assert_eq!(grammar[0]["sense_order"], 2);
    assert_eq!(grammar[0]["pattern_id"], 9);
    assert_eq!(grammar[0]["region"], 1);
    assert_eq!(grammar[0]["role"], "construction");
    assert_eq!(grammar[0]["note"], "Sense two only");
    let relations = json_rows(
        connection,
        detail_sql::RELATIONS,
        Parameters::Positional(&[&1_i32, &1_i32]),
    )?;
    assert_eq!(relations.len(), 3);
    let entry = relations
        .iter()
        .find(|row| row["sense_order"].is_null())
        .ok_or("Missing entry relation")?;
    assert_eq!(entry["relation_type"], "see_also");
    assert_eq!(entry["direction"], "outgoing");
    assert!(entry["target_sense_id"].is_null());
    let outgoing = relations
        .iter()
        .find(|row| row["sense_id"] == 12)
        .ok_or("Missing sense relation")?;
    assert_eq!(outgoing["sense_order"], 2);
    assert_eq!(outgoing["target_entry_id"], 2);
    assert_eq!(outgoing["target_sense_id"], 22);
    assert_eq!(outgoing["target_sense_order"], 2);
    assert_eq!(outgoing["relation_type"], "related_term");
    assert_eq!(outgoing["direction"], "outgoing");
    let incoming = relations
        .iter()
        .find(|row| row["direction"] == "incoming")
        .ok_or("Missing incoming relation")?;
    assert_eq!(incoming["sense_id"], 11);
    assert_eq!(incoming["sense_order"], 1);
    assert_eq!(incoming["target_entry_id"], 3);
    assert_eq!(incoming["target_sense_id"], 31);
    assert_eq!(incoming["relation_type"], "antonym");
    assert!(
        json_rows(
            connection,
            detail_sql::GRAMMAR_LINKS,
            Parameters::Positional(&[&3_i32])
        )?
        .is_empty()
    );
    Ok(())
}
