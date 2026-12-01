use std::{error::Error, path::PathBuf};

use crate::{
    artifact::read_snapshot, database::GeneratorDatabase, inputs::verify, schema::create_schema,
};

use super::*;

fn fixture() -> Result<GeneratorDatabase, Box<dyn Error>> {
    let database = GeneratorDatabase::open()?;
    create_schema(database.connection())?;
    Ok(database)
}

fn csv(rows: &str) -> Vec<u8> {
    let rows = rows.replace(SCARBOROUGH_TITLE, &format!("\"{SCARBOROUGH_TITLE}\""));
    format!("traditional_chinese,english_translation,source_title\n{rows}").into_bytes()
}

#[test]
fn literal_labels_are_removed_without_losing_translation_text() {
    for (original, expected) in [
        (
            "Every effect has its cause. Lit. : Rivers have sources, trees have roots.",
            "Every effect has its cause. Rivers have sources, trees have roots.",
        ),
        ("Lit.: Rivers have sources.", "Rivers have sources."),
        ("Practice makes perfect. Lit.", "Practice makes perfect."),
        (
            "Meaning. Lit.; Literal wording.",
            "Meaning. Literal wording.",
        ),
        (
            "  A\tmeaning.\nLit. Another\u{a0}meaning.  ",
            "A meaning. Another meaning.",
        ),
        (
            "Meaning. Lit. : Literal. Lit.: Another.",
            "Meaning. Literal. Another.",
        ),
        (
            "The candle is lit. Literature survives.",
            "The candle is lit. Literature survives.",
        ),
        ("NotLit. Keep Lit.erature.", "NotLit. Keep Lit.erature."),
    ] {
        assert_eq!(refine_translation(original), expected);
    }
}

#[test]
fn csv_quoting_duplicates_variants_and_provenance_are_preserved() -> Result<(), Box<dyn Error>> {
    let database = fixture()?;
    let data = csv(&format!(
        "水有源頭,\"Cause. Lit. : Rivers have sources, trees have roots.\",{SCARBOROUGH_TITLE}\n\
         水有源頭,\" Cause. Rivers have sources, trees have roots. \",{SCARBOROUGH_TITLE}\n\
         水有源頭,\"A different translation.\",{SCARBOROUGH_TITLE}\n\
         知足常足,\"Be content,\nthen say \"\"enough\"\".\",{WIKISOURCE_TITLE}\n\
         ,,{SCARBOROUGH_TITLE}\n"
    ));
    let summary = import_bytes(database.connection(), &data)?;
    assert_eq!(summary.source_rows, 5);
    assert_eq!(summary.imported, 3);
    assert_eq!(summary.duplicates, 1);
    assert_eq!(summary.empty_rows, 1);
    let snapshot = read_snapshot(database.connection())?;
    assert_eq!(snapshot.data_sources.len(), 2);
    let values = snapshot
        .proverbs
        .iter()
        .map(|row| serde_json::from_str::<serde_json::Value>(row))
        .collect::<Result<Vec<_>, _>>()?;
    assert!(values.iter().any(|row| row["english_translation"]
        == "Be content, then say \"enough\"."
        && row["source_id"] == WIKISOURCE_ID));
    assert!(
        values.iter().any(
            |row| row["english_translation"] == "Cause. Rivers have sources, trees have roots."
        )
    );
    assert_eq!(
        values
            .iter()
            .filter(|row| row["traditional"] == "水有源頭")
            .count(),
        2
    );
    for (index, row) in values.iter().enumerate() {
        assert_eq!(row["proverb_id"], index + 1);
    }
    Ok(())
}

#[test]
fn incomplete_unknown_and_malformed_rows_fail_without_writing() -> Result<(), Box<dyn Error>> {
    let database = fixture()?;
    for data in [
        csv(&format!("水有源頭,,{SCARBOROUGH_TITLE}\n")),
        csv(&format!(",An English translation,{SCARBOROUGH_TITLE}\n")),
        csv(&format!("水有源頭,Lit. :,{SCARBOROUGH_TITLE}\n")),
        csv("水有源頭,Translation,Unknown source\n"),
        csv(&format!(
            "水有源頭,\"Unclosed translation,{SCARBOROUGH_TITLE}\n"
        )),
        "wrong_header,english_translation,source_title\n字,Text,Unknown\n"
            .as_bytes()
            .to_vec(),
        csv(&format!(",,{SCARBOROUGH_TITLE}\n")),
    ] {
        assert!(import_bytes(database.connection(), &data).is_err());
        let snapshot = read_snapshot(database.connection())?;
        assert!(snapshot.proverbs.is_empty());
        assert!(snapshot.data_sources.is_empty());
    }
    Ok(())
}

#[test]
fn failed_insertion_rolls_back_source_metadata() -> Result<(), Box<dyn Error>> {
    let database = fixture()?;
    let connection = database.connection();
    connection.execute(
        "INSERT INTO data_sources VALUES ('existing','Existing','1',repeat('0',64),'test','test')",
        Parameters::None,
    )?;
    connection.execute(
        "INSERT INTO proverbs VALUES (1,'字','Existing','existing')",
        Parameters::None,
    )?;
    let before = read_snapshot(connection)?;
    let data = csv(&format!("水有源頭,New translation,{SCARBOROUGH_TITLE}\n"));
    assert!(import_bytes(connection, &data).is_err());
    assert_eq!(read_snapshot(connection)?, before);
    Ok(())
}

#[test]
fn bundled_csv_import_is_deterministic_and_keeps_all_nonempty_rows() -> Result<(), Box<dyn Error>> {
    let bytes = include_bytes!("../../data/chinese_proverbs.csv");
    let first = fixture()?;
    let summary = import_bytes(first.connection(), bytes)?;
    assert_eq!(summary.source_rows, 3036);
    assert_eq!(summary.empty_rows, 1);
    assert_eq!(summary.duplicates, 0);
    assert_eq!(summary.imported, 3035);
    assert!(summary.refined_translations >= 222);
    let expected = read_snapshot(first.connection())?;
    assert!(expected.proverbs.iter().all(|row| !row.contains("Lit.")));
    let second = fixture()?;
    assert_eq!(import_bytes(second.connection(), bytes)?, summary);
    assert_eq!(read_snapshot(second.connection())?, expected);
    for row in &expected.data_sources {
        let value: serde_json::Value = serde_json::from_str(row)?;
        assert_eq!(value["source_sha256"], sha256_hex(bytes));
    }
    Ok(())
}

#[test]
fn importer_requires_a_verified_manifest_source() -> Result<(), Box<dyn Error>> {
    let database = fixture()?;
    let manifest =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/inputs/MANIFEST.toml");
    let inputs = verify(&manifest)?;
    assert!(matches!(
        import_proverbs(database.connection(), &inputs),
        Err(ProverbImportError::MissingSource)
    ));
    Ok(())
}
