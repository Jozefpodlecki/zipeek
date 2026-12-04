use std::path::Path;

use super::{
    domain::{StrokeMedian, StrokePath, StrokeRecord, StrokeReference},
    *,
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
fn geometry_rejects_empty_paths_bad_counts_coordinates_and_medians() {
    for json in [
        r#"{"strokes":[],"medians":[]}"#,
        r#"{"strokes":["M 0 0"],"medians":[]}"#,
        r#"{"strokes":[" "],"medians":[[[0,0],[1,1]]]}"#,
        r#"{"strokes":["<script>"],"medians":[[[0,0],[1,1]]]}"#,
        r#"{"strokes":["M 0 0"],"medians":[[[0,0]]]}"#,
        r#"{"strokes":["M 0 0"],"medians":[[[0,0],[2048,0]]]}"#,
    ] {
        assert!(
            StrokeRecord::parse(
                HanziCharacter::from_path(Path::new("人.json")).unwrap(),
                json.as_bytes(),
            )
            .is_err(),
            "{json}"
        );
    }
}

#[test]
fn original_geometry_and_order_are_retained() {
    let record = StrokeRecord::parse(
        HanziCharacter::from_path(Path::new("人.json")).unwrap(),
        br#"{"strokes":["M 0 0","M 1 1"],"medians":[[[0,900],[1024,-124]],[[1,1],[2,2]]],"radStrokes":[0]}"#,
    )
    .unwrap();
    assert_eq!(record.reference.strokes[0].as_str(), "M 0 0");
    assert_eq!(record.reference.strokes[1].as_str(), "M 1 1");
    assert_eq!(
        record.reference.medians[0].points(),
        [[0.0, 900.0], [1024.0, -124.0]]
    );
}

#[test]
fn filenames_are_single_characters_including_radicals_and_supplementary_planes() {
    for name in ["人.json", "⺀.json", "𠀀.json"] {
        assert!(HanziCharacter::from_path(Path::new(name)).is_ok());
    }
    for name in ["all.json", "4eba.json", "ab.json", "a.json"] {
        assert!(HanziCharacter::from_path(Path::new(name)).is_err());
    }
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
fn source_identity_requires_pinned_repository_and_revision() {
    let mut identity = super::domain::SourceIndex {
        repository: super::domain::HANZI_WRITER_REPOSITORY.to_owned(),
        revision: "0123456789012345678901234567890123456789".to_owned(),
        files: vec![SourceFile::from_bytes("data/人.json", b"{}")],
        license: SourceFile::from_bytes("ARPHICPL.TXT", b"license"),
    };
    assert!(identity.validate().is_ok());
    assert_eq!(
        identity.provenance_url(),
        "https://github.com/chanind/hanzi-writer-data/tree/0123456789012345678901234567890123456789"
    );
    identity.files[0].path = "../人.json".to_owned();
    assert!(identity.validate().is_err());
    identity.files[0].path = "data/人.json".to_owned();
    identity.repository = "https://example.org/replacement.git".to_owned();
    assert!(identity.validate().is_err());
}

#[test]
fn validated_geometry_types_preserve_json_shape() {
    let path = StrokePath::try_from("M 0 0".to_owned()).unwrap();
    let median = StrokeMedian::try_from(vec![[0.0, -124.0], [1024.0, 900.0]]).unwrap();

    assert_eq!(serde_json::to_string(&path).unwrap(), r#""M 0 0""#);
    assert_eq!(
        serde_json::to_string(&median).unwrap(),
        "[[0.0,-124.0],[1024.0,900.0]]"
    );
    assert!(StrokePath::try_from("M 0 <script>".to_owned()).is_err());
    assert!(StrokeMedian::try_from(vec![[0.0, 0.0]]).is_err());
    assert!(StrokeMedian::try_from(vec![[f64::NAN, 0.0], [1.0, 1.0]]).is_err());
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
        .chain(std::iter::once(Err(StrokeImportError::Checksum {
            path: "data/坏.json".into(),
        })));
    let result = StrokeRepository::new(connection).insert_stream(
        "stroke-test",
        &"1".repeat(40),
        &"0".repeat(64),
        "https://example.invalid",
        records,
    );
    assert!(matches!(result, Err(StrokeImportError::Checksum { .. })));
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
