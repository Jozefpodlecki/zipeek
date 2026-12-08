use super::{
    SourceIndex,
    records::{cedict, numeric},
    tools,
};
use serde_json::json;
use std::{path::Path, rc::Rc};
use zipeek_ai_tools::{ToolOutcome, ToolRejection};

#[test]
fn source_readings_and_references() {
    assert_eq!(numeric("Xiāng jiāo"), "xiang1 jiao1");
    let record = cedict("異體 异体 [yi4 ti3] /variant of 異形|异形[yi4 xing2]/", 7).unwrap();
    assert_eq!(record.record_id, 7);
    assert_eq!(record.references[0].target, "异形");
    assert_eq!(record.references[0].pinyin.as_deref(), Some("yi4 xing2"));
}

#[test]
fn pinned_lookup_registry() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let index = Rc::new(
        SourceIndex::load(&root.join("data"), &root.join("../zipeek-db-gen/data")).unwrap(),
    );
    assert_eq!(
        tools::registry(Rc::clone(&index))
            .unwrap()
            .definitions()
            .len(),
        8
    );
    let result = tools::invoke(
        &index,
        "lookup_source",
        json!({"query":"香蕉","snapshot_id":1,"limit":1}),
    )
    .unwrap();
    assert!(result["total"].as_u64().unwrap() > 0);
    assert_eq!(result["items"][0]["snapshot_id"], 1);
    assert!(tools::invoke(&index, "lookup_source", json!({"limit":11})).is_err());
    assert!(tools::invoke(&index, "lookup_source", json!({})).is_err());
    // A source filter without a search term is a model-correctable rejection,
    // not an empty successful lookup or a fatal handler failure.
    for args in [json!({"snapshot_id":1,"limit":1}), json!({"query":"  "})] {
        assert!(matches!(
            tools::invoke_validated(&index, "lookup_source", args.clone()).unwrap(),
            ToolOutcome::Rejected(ToolRejection::InvalidArguments(_))
        ));
        assert!(tools::invoke(&index, "lookup_source", args).is_err());
    }
    assert!(
        tools::invoke(
            &index,
            "lookup_source",
            json!({"snapshot_id":6,"query":"香蕉"})
        )
        .is_err()
    );
    let by_reading = tools::invoke(
        &index,
        "lookup_source",
        json!({"pinyin":"xiang1 jiao1","snapshot_id":1,"limit":1}),
    )
    .unwrap();
    assert!(by_reading["total"].as_u64().unwrap() > 0);
    let rubric = tools::invoke(
        &index,
        "get_difficulty_rubric",
        json!({"entity":"vocabulary","metric":"frequency"}),
    )
    .unwrap();
    assert_eq!(rubric["metric"]["rubric"].as_array().unwrap().len(), 10);
}

#[test]
fn reference_aliases_preserve_direction_and_original_gloss() {
    use super::records::ReferenceKind;

    for prefix in [
        "abbr. for ",
        "abbr. of ",
        "abbr for ",
        "abbr of ",
        "abbreviation of ",
        "abbreviation for ",
    ] {
        let annotation = format!("{prefix}人力資源|人力资源[ren2 li4 zi1 yuan2]");
        let line = format!("人資 人资 [ren2 zi1] /{annotation}/");
        let record = cedict(&line, 1).unwrap();
        assert_eq!(record.references[0].kind, ReferenceKind::Abbreviation);
        assert_eq!(record.references[0].annotation, annotation);
        assert_eq!(record.references[0].target, "人力资源");
        assert_eq!(record.meaning_glosses().count(), 0);
    }
    let record = cedict(
        "人力資源 人力资源 [ren2 li4 zi1 yuan2] /human resources/abbr. to 人資|人资[ren2 zi1]/",
        2,
    )
    .unwrap();
    assert_eq!(record.references[0].kind, ReferenceKind::AbbreviatedTo);
    assert_eq!(
        record.meaning_glosses().collect::<Vec<_>>(),
        vec!["human resources"]
    );
    let record = cedict("甲 甲 [jia3] /a definition/see also 乙[yi3]/", 3).unwrap();
    assert_eq!(record.references[0].target, "乙");
    assert_eq!(record.references[0].kind, ReferenceKind::SeeAlso);
}
