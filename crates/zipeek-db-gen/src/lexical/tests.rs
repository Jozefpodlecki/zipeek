use super::*;
use crate::{
    database::GeneratorDatabase, reference_data::import_catalogue, schema::create_schema, search,
};
use std::path::Path;
use zipeek_assets::inputs::verify;
use zipeek_data_protocol::{Dictionary, decode_dictionary, encode_dictionary};
use zipeek_db::native::{Connection, Parameters};

fn fixture() -> Result<Dictionary, Box<dyn std::error::Error>> {
    let mut dictionary: Dictionary = serde_json::from_str(include_str!(
        "../../../zipeek-data-compiler/data/metadata.json"
    ))?;
    dictionary.entries = [
        include_str!("../../../zipeek-data-compiler/data/001.jsonl"),
        include_str!("../../../zipeek-data-compiler/data/002.jsonl"),
        include_str!("../../../zipeek-data-compiler/data/003.jsonl"),
    ]
    .into_iter()
    .flat_map(str::lines)
    .map(serde_json::from_str)
    .collect::<Result<_, _>>()?;
    Ok(decode_dictionary(&encode_dictionary(dictionary)?)?)
}

fn count(connection: &Connection, query: &'static str) -> Result<i64, Box<dyn std::error::Error>> {
    Ok(search::count(connection, query)?)
}

#[test]
fn curated_dictionary_preserves_identity_forms_classifiers_and_grammar()
-> Result<(), Box<dyn std::error::Error>> {
    let dictionary = fixture()?;
    let db = GeneratorDatabase::open()?;
    let connection = db.connection();
    create_schema(connection)?;
    import_catalogue(connection, include_bytes!("../../data/categories.csv"))?;
    for pattern in &dictionary.grammar_pattern_ids {
        connection.execute(
            "INSERT INTO grammar_patterns (id,label,pinyin,explanation,provenance) VALUES ($1,'Fixture',NULL,'Fixture','Fixture')",
            Parameters::Positional(&[&(pattern.get() as i32)]),
        )?;
    }
    repository::LexicalRepository::new(connection).insert(&dictionary, &"a".repeat(64))?;
    search::populate(connection)?;
    assert_eq!(
        count(connection, "SELECT count(*) FROM lexical_entries")?,
        dictionary.entries.len() as i64
    );
    assert_eq!(
        count(connection, "SELECT count(*) FROM lexical_senses")?,
        dictionary
            .entries
            .iter()
            .map(|entry| entry.senses.len() as i64)
            .sum::<i64>()
    );
    assert_eq!(
        count(
            connection,
            "SELECT count(*) FROM word_search_keys k JOIN lexical_entries w ON w.id=k.word_id WHERE k.simplified='B超' AND w.simplified='B型超声'"
        )?,
        1
    );
    assert_eq!(
        count(
            connection,
            "SELECT count(*) FROM lexical_classifiers c JOIN lexical_senses s ON s.id=c.sense_id JOIN lexical_entries w ON w.id=s.entry_id WHERE w.simplified='菜'"
        )?,
        4
    );
    assert!(
        count(
            connection,
            "SELECT count(*) FROM lexical_grammar_links g JOIN lexical_senses s ON s.id=g.sense_id JOIN lexical_entries w ON w.id=s.entry_id WHERE w.simplified='在' AND g.pattern_id=9"
        )? > 0
    );
    assert_eq!(
        count(
            connection,
            "SELECT count(*) FROM lexical_sense_categories c JOIN lexical_senses s ON s.id=c.sense_id JOIN lexical_entries w ON w.id=s.entry_id WHERE w.simplified='爱因斯坦' AND c.category_id=213"
        )?,
        1
    );
    assert_eq!(
        count(
            connection,
            "SELECT count(*) FROM lexical_entries WHERE id=1 AND kind='term' AND review_status='reviewed' AND hanzi_count=0 AND character_count=3"
        )?,
        1
    );
    assert_eq!(
        count(
            connection,
            "SELECT count(*) FROM lexical_entries WHERE simplified='B型超声' AND hanzi_count=3 AND character_count=4"
        )?,
        1
    );
    assert_eq!(
        count(
            connection,
            "SELECT count(*) FROM word_characters wc JOIN lexical_entries e ON e.id=wc.word_id WHERE e.simplified='110'"
        )?,
        0
    );
    assert_eq!(
        count(
            connection,
            "SELECT count(*) FROM word_characters wc JOIN lexical_entries e ON e.id=wc.word_id WHERE e.simplified='B型超声'"
        )?,
        3
    );
    Ok(())
}

#[test]
fn corrupt_protobuf_is_rejected_before_database_insertion() {
    assert!(decode_dictionary(&[255, 255, 255]).is_err());
}

#[test]
fn grammar_fingerprint_is_informational_during_wip()
-> Result<(), Box<dyn std::error::Error>> {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR")).join("data/MANIFEST.toml");
    let inputs = verify(&manifest)?;
    let mut dictionary: Dictionary = serde_json::from_str(include_str!(
        "../../../zipeek-data-compiler/data/metadata.json"
    ))?;
    dictionary.grammar_catalogue_sha256 = "0".repeat(64);
    let mut compiled = CompiledDictionary {
        dictionary,
        sha256: String::new(),
        size_bytes: 0,
    };
    compiled.verify_catalogues(&inputs)?;
    compiled.dictionary.category_catalogue_sha256 = "0".repeat(64);
    assert!(matches!(
        compiled.verify_catalogues(&inputs),
        Err(LexicalImportError::Catalogue("vocabulary-categories"))
    ));
    Ok(())
}
