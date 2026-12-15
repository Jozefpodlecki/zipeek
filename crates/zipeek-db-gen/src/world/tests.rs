use super::*;
use crate::schema;
use std::str;
use std::{error::Error, fs, path::Path};
use zipeek_db::native::{GeneratorDatabase, Parameters};

fn fixture() -> Result<(GeneratorDatabase, Vec<Vec<u8>>), Box<dyn Error>> {
    let database = GeneratorDatabase::open()?;
    schema::create_schema(database.connection())?;
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/world");
    crate::reference_data::import_catalogue(
        database.connection(),
        include_bytes!("../../data/categories.csv"),
    )?;
    database.session().execute_batch("world fixture seed.sql", &fs::read_to_string(root.join("seed.sql"))?)?;
    let files = SOURCES
        .iter()
        .map(|source| fs::read(root.join(format!("{}.csv", source.name))))
        .collect::<Result<Vec<_>, _>>()?;
    Ok((database, files))
}

fn import(database: &GeneratorDatabase, files: &[Vec<u8>]) -> Result<(), WorldImportError> {
    import_files(
        database.connection(),
        &files.iter().map(Vec::as_slice).collect::<Vec<_>>(),
    )
}

#[test]
fn mixed_features_share_sets_and_all_membership_kinds_are_queryable() -> Result<(), Box<dyn Error>>
{
    let (database, files) = fixture()?;
    import(&database, &files)?;
    let connection = database.connection();
    assert_eq!(
        crate::grammar::count(
            connection,
            "SELECT count(*) FROM world_feature_sets WHERE set_id = 'vocabulary'"
        )?,
        2
    );
    assert_eq!(
        crate::grammar::count(
            connection,
            &format!("SELECT count(*) FROM ({})", zipeek_db::world::MEMBERSHIP)
        )?,
        5
    );
    for query in [
        zipeek_db::world::INVENTORY.to_owned(),
        zipeek_db::world::sets_query(false),
    ] {
        connection.query(&query, Parameters::None)?.drain()?;
    }
    connection
        .query(
            &zipeek_db::world::preview_query(false),
            Parameters::Positional(&[&"vocabulary", &10_u32, &0_u32]),
        )?
        .drain()?;
    Ok(())
}

#[test]
fn duplicate_associations_invalid_references_and_kind_mismatches_roll_back()
-> Result<(), Box<dyn Error>> {
    for (source, record) in [
        ("world-feature-sets", "river,vocabulary,3\n"),
        ("world-feature-sets", "unknown,vocabulary,3\n"),
        ("materials-grammar", "vocabulary,2,0\n"),
        ("materials-grammar", "grammar,2,9999\n"),
        ("materials-vocabulary", "vocabulary,2,1\n"),
        ("materials-vocabulary", "vocabulary,2,9999\n"),
        ("world-features", "river,jade,Duplicate,3\n"),
        ("materials-sets", "invalid,unknown,Invalid,Fixture,6\n"),
    ] {
        let (database, mut files) = fixture()?;
        let index = SOURCES
            .iter()
            .position(|item| item.name == source)
            .ok_or("missing source")?;
        files[index].extend_from_slice(record.as_bytes());
        assert!(
            import(&database, &files).is_err(),
            "accepted {source}: {record}"
        );
        assert_eq!(
            crate::grammar::count(database.connection(), "SELECT count(*) FROM material_sets")?,
            0
        );
        assert_eq!(
            crate::grammar::count(database.connection(), "SELECT count(*) FROM world_regions")?,
            0
        );
    }
    Ok(())
}

#[test]
fn empty_sets_invalid_headers_and_invalid_identifiers_are_rejected() -> Result<(), Box<dyn Error>> {
    for (source, replacement) in [
        ("materials-grammar", "set_id,position,pattern_id\n"),
        ("world-regions", "id,title,wrong\n"),
        ("world-regions", "id,title,display_order\nBad,Region,1\n"),
    ] {
        let (database, mut files) = fixture()?;
        let index = SOURCES
            .iter()
            .position(|item| item.name == source)
            .ok_or("missing source")?;
        files[index] = replacement.as_bytes().to_vec();
        assert!(import(&database, &files).is_err());
    }
    Ok(())
}

#[test]
fn csv_row_order_does_not_change_ordered_material_content() -> Result<(), Box<dyn Error>> {
    let (first, files) = fixture()?;
    let (second, mut reversed) = fixture()?;
    for file in &mut reversed {
        let text = str::from_utf8(file)?;
        let mut lines = text.lines();
        let header = lines.next().ok_or("missing header")?;
        let mut records = lines.collect::<Vec<_>>();
        records.reverse();
        *file = format!("{header}\n{}\n", records.join("\n")).into_bytes();
    }
    import(&first, &files)?;
    import(&second, &reversed)?;
    assert_eq!(
        crate::artifact::read_snapshot(first.connection())?.world,
        crate::artifact::read_snapshot(second.connection())?.world
    );
    Ok(())
}

#[test]
fn shared_learning_targets_preserve_membership_and_recognition_identity() -> Result<(), Box<dyn Error>> {
    let (database, files) = fixture()?;
    import(&database, &files)?;
    let connection = database.connection();
    assert_eq!(
        grammar::count(connection, "SELECT count(*) FROM learning_targets")?,
        5
    );
    assert_eq!(
        grammar::count(connection, "SELECT count(*) FROM material_membership WHERE kind = 'character' AND target_type = 'graphic_unit' AND domain = 'hanzi' AND material_id = 'a'")?,
        1
    );
    assert_eq!(
        grammar::count(connection, "SELECT count(*) FROM material_progress_manifest WHERE set_id = 'character' AND total_items = 1 AND membership_fingerprint = sha256(sha256('hanzi:a'))")?,
        1
    );
    connection.execute(
        "INSERT INTO material_sets VALUES ('extra-grammar', 'grammar', 'Extra grammar', '', 6)",
        Parameters::None,
    )?;
    connection.execute(
        "INSERT INTO material_members VALUES ('extra-grammar', 'grammar', 1, 'grammar_construction', '0')",
        Parameters::None,
    )?;
    assert_eq!(
        grammar::count(connection, "SELECT count(*) FROM material_membership WHERE target_type = 'grammar_construction' AND material_id = '0'")?,
        2
    );
    assert_eq!(grammar::count(connection, "SELECT count(*) FROM unresolved_learning_targets")?, 0);
    connection.execute("INSERT INTO learning_targets VALUES ('lexical_entry', 'wrong'), ('lexical_entry', '999')", Parameters::None)?;
    assert_eq!(grammar::count(connection, "SELECT count(*) FROM unresolved_learning_targets")?, 2);
    for statement in [
        "INSERT INTO material_members VALUES ('extra-grammar', 'grammar', 2, 'lexical_entry', '1')",
        "INSERT INTO material_members VALUES ('extra-grammar', 'vocabulary', 2, 'lexical_entry', '1')",
        "INSERT INTO material_members VALUES ('extra-grammar', 'grammar', 2, 'grammar_construction', '999')",
        "INSERT INTO material_members VALUES ('extra-grammar', 'grammar', 2, 'grammar_construction', '0')",
        "INSERT INTO lexical_entry_targets VALUES ('lexical_entry', 'wrong', 1)",
        "INSERT INTO lexical_entry_targets VALUES ('graphic_unit', 'a', 1)",
        "INSERT INTO lexical_entry_targets VALUES ('lexical_entry', '999', 999)",
    ] {
        assert!(connection.execute(statement, Parameters::None).is_err(), "accepted {statement}");
    }
    Ok(())
}
