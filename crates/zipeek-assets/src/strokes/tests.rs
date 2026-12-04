use std::path::Path;
use super::*;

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
fn source_identity_requires_pinned_repository_and_revision() {
    let mut identity = SourceIndex {
        repository: HANZI_WRITER_REPOSITORY.to_owned(),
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
