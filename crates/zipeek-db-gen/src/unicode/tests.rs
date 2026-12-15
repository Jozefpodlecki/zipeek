use super::repository::UnicodeRepository;
use super::*;
use super::{
    archive::read_unihan_member,
    parse::{parse_radicals, parse_unihan, radical_number},
};
use crate::{artifact::read_snapshot, database::GeneratorDatabase, schema::create_schema};
use zipeek_db::native::Parameters;

#[test]
fn supports_radical_variants_and_multiple_assignments() {
    let forms = parse_radicals(b"1; 2F00; 4E00\n90; 2F59; 723F\n90'; 2EA8; 4E2C\n")
        .err()
        .expect("incomplete radical inventory must fail");
    assert!(forms.to_string().contains("missing canonical"));
    assert_eq!(radical_number("90'"), Some(90));
    assert_eq!(radical_number("90''"), Some(90));
    assert_eq!(radical_number("0"), None);
}

#[test]
fn unicode_radical_file_has_all_canonical_forms() {
    let forms =
        parse_radicals(include_bytes!("../../data/unicode/17.0.0/CJKRadicals.txt")).unwrap();
    assert_eq!(
        forms
            .iter()
            .filter(|form| form.key == form.number.to_string())
            .count(),
        214
    );
    assert_eq!(forms.len(), 246);
}

#[tokio::test]
async fn extracts_verified_unihan_member_directly_from_zip() {
    let archive = include_bytes!("../../data/unicode/17.0.0/Unihan.zip");
    let text = read_unihan_member(archive).await.unwrap();
    let forms =
        parse_radicals(include_bytes!("../../data/unicode/17.0.0/CJKRadicals.txt")).unwrap();
    let (radicals, strokes) = parse_unihan(&text, &forms).unwrap();
    assert!(!radicals.is_empty());
    assert!(!strokes.is_empty());
}

#[tokio::test]
async fn invalid_zip_fails_explicitly() {
    assert!(matches!(
        read_unihan_member(b"invalid zip").await,
        Err(UnicodeImportError::Archive(_))
    ));
}

#[test]
fn unihan_source_preserves_multiple_radicals() {
    let forms =
        parse_radicals(include_bytes!("../../data/unicode/17.0.0/CJKRadicals.txt")).unwrap();
    let (assigned, strokes) = parse_unihan(
        b"U+4E00\tkRSUnicode\t1.0 2.-2\nU+4E00\tkTotalStrokes\t1\n",
        &forms,
    )
    .unwrap();
    assert_eq!(assigned.len(), 2);
    assert_eq!(assigned[0].kind, "dictionary_radical");
    assert_eq!(assigned[1].kind, "other_radical");
    assert_eq!(assigned[1].residual, -2);
    assert_eq!(strokes[0].strokes, 1);
}

#[test]
fn repository_imports_unicode_records_atomically() {
    let database = GeneratorDatabase::open().unwrap();
    let connection = database.connection();
    create_schema(connection).unwrap();
    connection
        .execute(
            "INSERT INTO graphic_units VALUES ('一')",
            Parameters::None,
        )
        .unwrap();
    connection.execute("INSERT INTO graphic_unit_representations VALUES ('一', 1, '一', 19968)", Parameters::None).unwrap();
    connection.execute("INSERT INTO lexical_graphic_units VALUES ('一')", Parameters::None).unwrap();

    let forms = [RadicalForm {
        number: 1,
        key: "1".to_owned(),
        symbol: Some("⼀".to_owned()),
        ideograph: "一".to_owned(),
    }];
    let radicals = [CharacterRadical {
        character: "一".to_owned(),
        number: 1,
        key: "1".to_owned(),
        residual: 0,
        kind: "dictionary_radical",
    }];
    let strokes = [CharacterStrokes {
        character: "一".to_owned(),
        strokes: 1,
    }];

    let counts = UnicodeRepository::new(connection)
        .import(
            b"radical source",
            b"unihan source",
            &forms,
            &radicals,
            &strokes,
        )
        .unwrap();
    assert_eq!(counts.radicals, 1);
    assert_eq!(counts.strokes, 1);

    let snapshot = read_snapshot(connection).unwrap();
    assert_eq!(snapshot.data_sources.len(), 2);
    assert_eq!(snapshot.graphic_indexing_schemes.len(), 1);
    assert_eq!(snapshot.radicals.len(), 1);
    assert_eq!(snapshot.radical_forms.len(), 1);
    assert_eq!(snapshot.character_radicals.len(), 1);
    assert_eq!(snapshot.stroke_counts.len(), 1);
}

#[test]
fn repository_rolls_back_sources_and_stages_after_invalid_stroke_count() {
    let database = GeneratorDatabase::open().unwrap();
    let connection = database.connection();
    create_schema(connection).unwrap();
    connection
        .execute(
            "INSERT INTO graphic_units VALUES ('一')",
            Parameters::None,
        )
        .unwrap();
    connection.execute("INSERT INTO graphic_unit_representations VALUES ('一', 1, '一', 19968)", Parameters::None).unwrap();
    connection.execute("INSERT INTO lexical_graphic_units VALUES ('一')", Parameters::None).unwrap();

    let forms = [RadicalForm {
        number: 1,
        key: "1".to_owned(),
        symbol: None,
        ideograph: "一".to_owned(),
    }];
    let radicals = [CharacterRadical {
        character: "一".to_owned(),
        number: 1,
        key: "1".to_owned(),
        residual: 0,
        kind: "dictionary_radical",
    }];
    let mut strokes = [CharacterStrokes {
        character: "一".to_owned(),
        strokes: 0,
    }];
    let repository = UnicodeRepository::new(connection);
    assert!(matches!(
        repository.import(
            b"radical source",
            b"unihan source",
            &forms,
            &radicals,
            &strokes
        ),
        Err(UnicodeImportError::Database(_))
    ));

    let snapshot = read_snapshot(connection).unwrap();
    assert!(snapshot.data_sources.is_empty());
    assert!(snapshot.graphic_indexing_schemes.is_empty());
    assert!(snapshot.radicals.is_empty());
    assert!(snapshot.radical_forms.is_empty());
    assert!(snapshot.character_radicals.is_empty());
    assert!(snapshot.stroke_counts.is_empty());

    strokes[0].strokes = 1;
    repository
        .import(
            b"radical source",
            b"unihan source",
            &forms,
            &radicals,
            &strokes,
        )
        .unwrap();
    assert_eq!(read_snapshot(connection).unwrap().stroke_counts.len(), 1);
}
