use std::path::Path;

use super::*;
use zipeek_assets::strokes::{
    HanziCharacter, StrokeMedian, StrokePath, StrokeRecord, StrokeReference, StrokeSourceError,
};

#[test]
fn all_pinned_originals_import_without_expanding_the_dictionary_inventory() {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR")).join("data/MANIFEST.toml");
    let prepared = crate::prepare(&manifest).unwrap();
    assert_eq!(
        import_strokes(prepared.database().connection(), prepared.inputs()).unwrap(),
        9574
    );
    let snapshot = crate::artifact::read_snapshot(prepared.database().connection()).unwrap();
    assert_eq!(snapshot.stroke_references.len(), 9574);
    assert!(snapshot.characters.is_empty());
    let human: serde_json::Value = snapshot
        .stroke_references
        .iter()
        .map(|row| serde_json::from_str::<serde_json::Value>(row).unwrap())
        .find(|row| row["character"] == "人")
        .unwrap();
    assert_eq!(human["stroke_count"], 2);
    assert!(
        snapshot
            .data_sources
            .iter()
            .any(|row| row.contains("Arphic Public License"))
    );
}

#[test]
fn repository_rolls_back_provenance_if_stroke_insertion_fails() {
    use crate::{artifact::read_snapshot, database::GeneratorDatabase, schema::create_schema};

    let database = GeneratorDatabase::open().unwrap();
    let connection = database.connection();
    create_schema(connection).unwrap();
    let mut references = [StrokeRecord {
        character: HanziCharacter::from_path(Path::new("人.json")).unwrap(),
        reference: StrokeReference {
            strokes: vec![],
            medians: vec![],
        },
    }];
    let repository = super::repository::StrokeRepository::new(connection);
    let source_id = "hanzi-writer-test";
    let revision = "0123456789012345678901234567890123456789";
    let digest = "0".repeat(64);
    let provenance = "https://example.org/verified-strokes";

    assert!(matches!(
        repository.insert(source_id, revision, &digest, provenance, &references),
        Err(StrokeImportError::Database(_))
    ));
    let snapshot = read_snapshot(connection).unwrap();
    assert!(snapshot.data_sources.is_empty());
    assert!(snapshot.stroke_references.is_empty());

    references[0].reference.strokes = vec![StrokePath::try_from("M 0 0".to_owned()).unwrap()];
    references[0].reference.medians =
        vec![StrokeMedian::try_from(vec![[0.0, 0.0], [1.0, 1.0]]).unwrap()];
    repository
        .insert(source_id, revision, &digest, provenance, &references)
        .unwrap();
    let snapshot = read_snapshot(connection).unwrap();
    assert_eq!(snapshot.data_sources.len(), 1);
    assert_eq!(snapshot.stroke_references.len(), 1);
}

#[test]
fn streaming_failure_rolls_back_previously_inserted_batches() {
    use crate::{artifact::read_snapshot, database::GeneratorDatabase, schema::create_schema};

    let database = GeneratorDatabase::open().unwrap();
    let connection = database.connection();
    create_schema(connection).unwrap();
    let records = (0x4e00..0x4e00 + crate::bulk::BULK_ROWS as u32)
        .map(|scalar| {
            let name = format!("{}.json", char::from_u32(scalar).unwrap());
            StrokeRecord::parse(
                HanziCharacter::from_path(Path::new(&name)).unwrap(),
                br#"{"strokes":["M 0 0 L 1 1"],"medians":[[[0,0],[1,1]]]}"#,
            )
        })
        .chain(std::iter::once(Err(StrokeSourceError::Checksum {
            path: "data/坏.json".into(),
        })));
    let result = StrokeRepository::new(connection).insert_stream(
        "stroke-test",
        &"1".repeat(40),
        &"0".repeat(64),
        "https://example.invalid",
        records,
    );
    assert!(matches!(
        result,
        Err(StrokeImportError::Source(
            StrokeSourceError::Checksum { .. }
        ))
    ));
    let snapshot = read_snapshot(connection).unwrap();
    assert!(snapshot.stroke_references.is_empty());
    assert!(snapshot.data_sources.is_empty());
}

#[test]
fn streaming_import_commits_full_batch_and_remainder() {
    use crate::{
        artifact::read_snapshot, bulk::BULK_ROWS, database::GeneratorDatabase,
        schema::create_schema,
    };

    let database = GeneratorDatabase::open().unwrap();
    let connection = database.connection();
    create_schema(connection).unwrap();
    let records = (0..=BULK_ROWS).map(|index| {
        let name = format!("{}.json", char::from_u32(0x4e00 + index as u32).unwrap());
        StrokeRecord::parse(
            HanziCharacter::from_path(Path::new(&name)).unwrap(),
            br#"{"strokes":["M 0 0 L 1 1"],"medians":[[[0,0],[1,1]]]}"#,
        )
    });
    let count = StrokeRepository::new(connection)
        .insert_stream(
            "stroke-test",
            &"1".repeat(40),
            &"0".repeat(64),
            "https://example.invalid",
            records,
        )
        .unwrap();
    assert_eq!(count, BULK_ROWS + 1);
    let snapshot = read_snapshot(connection).unwrap();
    assert_eq!(snapshot.stroke_references.len(), BULK_ROWS + 1);
    assert_eq!(snapshot.data_sources.len(), 1);
}
