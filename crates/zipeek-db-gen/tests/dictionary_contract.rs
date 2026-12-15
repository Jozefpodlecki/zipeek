use std::error::Error;

use zipeek_db::{
    dictionary::{
        DICTIONARY_SCHEMA_VERSION, DictionarySchema, DictionarySchemaError, MeaningSelection,
        WordProjection, WordProjectionRow, word_summary_rows,
    },
    native::{Connection, DatabaseSession, GeneratorDatabase, Parameters, inspect_dictionary_schema},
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
    assert_eq!(DICTIONARY_SCHEMA_VERSION, 1);

    DictionarySchema::validate(mismatches(
        connection,
        &DictionarySchema::structure_query(),
    )?)?;
    DictionarySchema::validate(mismatches(connection, &DictionarySchema::version_query())?)?;

    assert_eq!(mismatches(connection, &DictionarySchema::language_query())?, 1);
    assert!(inspect_dictionary_schema(connection)?.validate().is_err());
    session.execute("INSERT INTO dictionary_language VALUES (1, 'cmn', 'cmn', 'Mandarin Chinese', '普通话')")?;
    assert_eq!(mismatches(connection, &DictionarySchema::language_query())?, 0);
    assert!(session.execute("INSERT INTO dictionary_language VALUES (2, 'pol', 'pl', 'Polish', 'Polski')").is_err());
    assert!(inspect_dictionary_schema(connection)?.validate().is_ok());
    session.execute("INSERT INTO learning_target_types VALUES ('lexical_entry', 'vocabulary')")?;
    session.execute("INSERT INTO learning_targets VALUES ('lexical_entry', 'unresolved')")?;
    assert_eq!(mismatches(connection, &DictionarySchema::learning_target_query())?, 1);
    assert!(inspect_dictionary_schema(connection)?.validate().is_err());
    session.execute("DELETE FROM learning_targets WHERE item_id = 'unresolved'")?;
    assert_eq!(mismatches(connection, &DictionarySchema::learning_target_query())?, 0);
    session.execute("UPDATE dictionary_schema SET version = 8")?;
    let report = inspect_dictionary_schema(connection)?;
    assert!(report.structure.is_empty());
    assert_eq!(report.mismatches(), 1);
    assert_eq!(report.version.as_ref().and_then(|version| version.minimum_version.as_deref()), Some("8"));
    assert!(report.validate().is_err());
    let count = mismatches(connection, &DictionarySchema::version_query())?;
    assert!(matches!(
        DictionarySchema::validate(count),
        Err(DictionarySchemaError::Incompatible { .. })
    ));

    session.execute(&format!("UPDATE dictionary_schema SET version = {DICTIONARY_SCHEMA_VERSION}"))?;
    session.execute("DROP TABLE word_summaries")?;
    assert_eq!(mismatches(connection, &DictionarySchema::version_query())?, 0);
    assert!(mismatches(connection, &DictionarySchema::structure_query())? > 0);

    session.execute("DROP VIEW category_ancestry")?;
    assert!(mismatches(connection, &DictionarySchema::structure_query())? > 0);
    let report = inspect_dictionary_schema(connection)?;
    assert_eq!(report.mismatches(), mismatches(connection, &DictionarySchema::structure_query())?);
    assert!(report.structure.iter().any(|row| row.table_name == "word_summaries" && row.kind == "table" && row.actual.is_none()));
    assert!(report.structure.iter().any(|row| row.table_name == "category_ancestry" && row.kind == "view"));
    session.execute("DROP TABLE dictionary_schema")?;
    let report = inspect_dictionary_schema(connection)?;
    assert!(report.version.is_none());
    assert!(report.validate().is_err());
    session.execute("CREATE TABLE dictionary_schema (version BIGINT)")?;
    let report = inspect_dictionary_schema(connection)?;
    assert!(report.structure.iter().any(|row| row.table_name == "dictionary_schema"
        && row.column_name.as_deref() == Some("version")
        && row.expected == "UINTEGER NOT NULL"
        && row.actual.as_deref() == Some("BIGINT NULL")));
    assert!(report.version.is_none());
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
    frequency_rank, kind, review_status, hanzi_count, character_count
) VALUES (1, '学', '學', 'xué', 'xue2', 9, 'word', 'reviewed', 1, 1)"#,
    )?;
    session.execute("INSERT INTO proficiency_frameworks VALUES ('hsk3', 'HSK 3.0', '3.0')")?;
    session.execute("INSERT INTO proficiency_levels VALUES ('hsk3', '2', '2', 2)")?;
    session.execute("INSERT INTO lexical_proficiency_assignments VALUES (1, 'hsk3', '2')")?;
    session.execute(
        "INSERT INTO lexical_senses (id, entry_id, sense_order, definition) VALUES (1, 1, 1, 'study')",
    )?;
    session.execute(&format!(
        "INSERT INTO word_summaries {}",
        word_summary_rows("SELECT id FROM lexical_entries")
    ))?;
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

use zipeek_db::dictionary::detail_sql;

#[test]
fn ranked_projection_preserves_candidate_order_and_materialised_meanings() -> Result<(), Box<dyn Error>> {
    let database = GeneratorDatabase::open()?;
    let connection = database.connection();
    let session = DatabaseSession::new(connection);
    create_schema(connection)?;
    session.execute("INSERT INTO lexical_entries (id,simplified,traditional,pinyin,pinyin_numeric,kind,review_status,hanzi_count,character_count) VALUES (1,'学','學','xué','xue2','word','reviewed',1,1),(2,'字','字','zì','zi4','word','reviewed',1,1),(3,'水','水','shuǐ','shui3','word','reviewed',1,1)")?;
    session.execute("INSERT INTO lexical_senses (id,entry_id,sense_order,definition,definition_zh) VALUES (1,1,1,NULL,NULL),(2,1,2,'fallback',NULL),(3,1,3,NULL,'学习'),(4,2,1,'character',NULL)")?;
    session.execute("INSERT INTO lexical_glosses VALUES (2,2,'learn'),(2,1,'study')")?;
    session.execute("INSERT INTO parts_of_speech VALUES ('verb','Verb'),('noun','Noun')")?;
    session.execute("INSERT INTO lexical_sense_pos VALUES (2,'verb'),(2,'noun'),(3,'verb')")?;
    session.execute(&format!("INSERT INTO word_summaries {}", word_summary_rows("SELECT id FROM lexical_entries")))?;
    let ranked = json_rows(
        connection,
        &WordProjection::ranked(3),
        Parameters::Positional(&[&2_u32, &3_u32, &1_u32]),
    )?;
    assert_eq!(ranked.iter().map(|row| row["id"].as_u64().unwrap()).collect::<Vec<_>>(), [2, 3, 1]);
    assert_eq!(ranked[0]["english"], "character");
    assert!(ranked[1]["english"].is_null());
    assert_eq!(ranked[2]["english"], "study; learn|学习");
    assert_eq!(ranked[2]["part_of_speech"], "noun,verb");
    let first = json_rows(connection, &WordProjection::select("SELECT * FROM lexical_entries WHERE id = 1", MeaningSelection::First), Parameters::None)?;
    assert_eq!(first[0]["english"], "study; learn");
    Ok(())
}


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

#[test]
fn graphic_structure_admission_checks_ordered_geometry() -> Result<(), Box<dyn Error>> {
    let database = GeneratorDatabase::open()?;
    let connection = database.connection();
    let session = DatabaseSession::new(connection);
    create_schema(connection)?;
    session.execute("INSERT INTO data_sources VALUES ('test-graphic', 'Test', '1', repeat('0', 64), 'test', 'test')")?;
    session.execute("INSERT INTO graphic_units VALUES ('letter'), ('other')")?;
    session.execute("INSERT INTO graphic_unit_representations VALUES ('letter', 1, 'ب', 1576), ('other', 1, 'ā', NULL)")?;
    session.execute("INSERT INTO graphic_glyphs VALUES ('glyph', 'letter', 'test-graphic', 'glyph', NULL, 'initial', 2)")?;
    session.execute("INSERT INTO graphic_handwriting_selections VALUES ('letter', 'glyph')")?;
    assert!(mismatches(connection, &DictionarySchema::graphic_structure_query())? > 0);
    session.execute("INSERT INTO graphic_strokes VALUES ('glyph', 1, 'path', 'median'), ('glyph', 2, 'path', 'median')")?;
    assert_eq!(mismatches(connection, &DictionarySchema::graphic_structure_query())?, 0);
    assert!(session.execute("INSERT INTO graphic_handwriting_selections VALUES ('other', 'glyph')").is_err());
    session.execute("INSERT INTO graphic_indexing_schemes VALUES ('test', 'Test', 'test-graphic')")?;
    session.execute("INSERT INTO graphic_index_categories VALUES (1, 'test', 'a', 'A', 'test-graphic')")?;
    session.execute("INSERT INTO graphic_index_category_forms VALUES (1, 'a', NULL, 'letter', 'canonical', 'test-graphic')")?;
    session.execute("INSERT INTO graphic_index_assignments VALUES ('other', 1, 'a', 'test-graphic', -1, 'test', 'test-graphic')")?;
    Ok(())
}
