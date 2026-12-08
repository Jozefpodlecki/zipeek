use serde_json::json;

use crate::lookup::{SourceRecord, cedict};

use super::{Reconciliation, ReconciliationIssue};

fn record(id: u32, text: &str) -> SourceRecord {
    cedict(text, id).unwrap()
}

#[test]
fn explicit_variant_has_one_owner_and_complete_provenance() {
    let graph = Reconciliation::from_records(&[
        record(
            72283,
            "犯怵 犯怵 [fan4 chu4] /to be afraid/to feel nervous/",
        ),
        record(72286, "犯憷 犯憷 [fan4 chu4] /variant of 犯怵[fan4 chu4]/"),
    ])
    .unwrap();
    let group = graph.group(72286).unwrap().unwrap();
    assert_eq!(group.owner, 72283);
    assert_eq!(group.preferred, 72283);
    assert_eq!(group.members, vec![72283, 72286]);
    assert_eq!(graph.group_count(), 1);
    graph.validate_link(72286, 72283).unwrap();
    let entry = json!({
        "sources":[{"snapshot_id":1,"record_id":72283}],
        "forms":[{"sources":[{"snapshot_id":1,"record_id":72286}]}]
    });
    graph.validate_provenance(72283, &entry).unwrap();
    assert!(
        graph
            .validate_provenance(72283, &json!({"sources":entry["sources"]}))
            .is_err()
    );
    assert!(graph.validate_provenance(72286, &entry).is_err());
}

#[test]
fn forward_reference_and_chain_schedule_earliest_member_but_keep_definition() {
    let graph = Reconciliation::from_records(&[
        record(1, "甲 甲 [jia3] /variant of 乙[jia3]/"),
        record(2, "乙 乙 [jia3] /old variant of 丙[jia3]/"),
        record(3, "丙 丙 [jia3] /a definition/"),
    ])
    .unwrap();
    graph.validate_structure(3).unwrap();
    let group = graph.group(1).unwrap().unwrap();
    assert_eq!(group.owner, 1);
    assert_eq!(group.preferred, 3);
    assert_eq!(group.members, vec![1, 2, 3]);
    assert_eq!(graph.linked_count(), 2);
    graph.validate_link(3, 1).unwrap();
    assert!(graph.validate_link(1, 3).is_err());
    let restored: Reconciliation =
        serde_json::from_slice(&serde_json::to_vec(&graph).unwrap()).unwrap();
    restored.validate_structure(3).unwrap();
    assert_eq!(graph.digest().unwrap(), restored.digest().unwrap());
}

#[test]
fn exact_duplicates_collapse_but_independent_homographs_are_not_merged() {
    let graph = Reconciliation::from_records(&[
        record(1, "甲 甲 [jia3] /first/one/"),
        record(2, "甲 甲 [jia3] /one/first/"),
        record(3, "乙 乙 [yi3] /second/"),
        record(4, "乙 乙 [yi3] /other meaning/"),
        record(5, "乙 乙 [yi4] /another reading/"),
    ])
    .unwrap();
    graph.validate_structure(5).unwrap();
    assert_eq!(graph.group(2).unwrap().unwrap().members, vec![1, 2]);
    assert!(matches!(
        graph.group(3).unwrap(),
        Err(ReconciliationIssue::SpellingConflict { .. })
    ));
    assert!(matches!(
        graph.group(4).unwrap(),
        Err(ReconciliationIssue::SpellingConflict { .. })
    ));
    assert_eq!(graph.group(5).unwrap().unwrap().members, vec![5]);
}

#[test]
fn unsafe_references_have_typed_deferrals() {
    let graph = Reconciliation::from_records(&[
        record(1, "甲 甲 [jia3] /variant of 乙[jia3]/"),
        record(2, "乙 乙 [jia3] /variant of 甲[jia3]/"),
        record(3, "丙 丙 [bing3] /variant of 丁[ding1]/"),
        record(4, "丁 丁 [ding1] /a definition/"),
        record(5, "戊 戊 [wu4] /variant of 己[wu4]/"),
        record(
            6,
            "庚 庚 [geng1] /an independent sense/variant of 丁[geng1]/",
        ),
        record(7, "辛 辛 [xin1] /see 丁[ding1]/"),
    ])
    .unwrap();
    graph.validate_structure(7).unwrap();
    assert!(matches!(
        graph.group(1).unwrap(),
        Err(ReconciliationIssue::Cycle { .. })
    ));
    assert!(matches!(
        graph.group(2).unwrap(),
        Err(ReconciliationIssue::Cycle { .. })
    ));
    assert!(matches!(
        graph.group(3).unwrap(),
        Err(ReconciliationIssue::DifferentReading { .. })
    ));
    assert!(matches!(
        graph.group(5).unwrap(),
        Err(ReconciliationIssue::MissingTarget { .. })
    ));
    assert!(matches!(
        graph.group(6).unwrap(),
        Err(ReconciliationIssue::UnsupportedReference)
    ));
    assert!(matches!(
        graph.group(7).unwrap(),
        Err(ReconciliationIssue::UnsupportedReference)
    ));
}

#[test]
fn ambiguous_target_is_not_selected_by_source_order() {
    let graph = Reconciliation::from_records(&[
        record(1, "甲 甲 [jia3] /variant of 乙[jia3]/"),
        record(2, "乙 乙 [jia3] /one definition/"),
        record(3, "乙 乙 [jia3] /another definition/"),
    ])
    .unwrap();
    assert!(
        matches!(graph.group(1).unwrap(), Err(ReconciliationIssue::AmbiguousTarget { candidates, .. }) if candidates == &vec![2, 3])
    );
}

#[test]
fn duplicate_ownership_does_not_depend_on_input_iteration_order() {
    let mut records = vec![
        record(1, "甲 甲 [jia3] /first/one/"),
        record(2, "甲 甲 [jia3] /one/first/"),
        record(3, "乙 乙 [jia3] /variant of 甲[jia3]/"),
    ];
    let expected = Reconciliation::from_records(&records)
        .unwrap()
        .digest()
        .unwrap();
    records.reverse();
    let graph = Reconciliation::from_records(&records).unwrap();
    assert_eq!(graph.digest().unwrap(), expected);
    assert_eq!(graph.group(3).unwrap().unwrap().preferred, 1);
}

#[test]
fn abbreviation_chain_and_its_variant_have_one_forward_owner() {
    let graph = Reconciliation::from_records(&[
        record(1, "甲 甲 [jia3] /variant of 乙[jia3]/"),
        record(2, "乙 乙 [jia3] /abbr of 丙[bing3]/"),
        record(3, "丙 丙 [bing3] /abbr. for 丁[ding1]/"),
        record(4, "丁 丁 [ding1] /one definition/abbr. to 丙[bing3]/"),
    ])
    .unwrap();
    graph.validate_structure(4).unwrap();
    let group = graph.group(1).unwrap().unwrap();
    assert_eq!(group.preferred, 4);
    assert_eq!(group.members, vec![1, 2, 3, 4]);
    assert_eq!(graph.abbreviation_count(), 3);
    for id in 1..=3 {
        assert!(graph.is_abbreviation(id));
    }
    assert!(!graph.is_abbreviation(4));
    assert_eq!(
        graph.reference_breakdown()["abbreviated_to"]["resolved_target"],
        1
    );
    let restored: Reconciliation =
        serde_json::from_slice(&serde_json::to_vec(&graph).unwrap()).unwrap();
    restored.validate_structure(4).unwrap();
    assert_eq!(restored.digest().unwrap(), graph.digest().unwrap());
}

#[test]
fn multi_gloss_and_mixed_abbreviations_do_not_block_full_form() {
    let graph = Reconciliation::from_records(&[
        record(1, "甲 甲 [jia3] /abbr. of 乙[yi3]/"),
        record(2, "乙 乙 [yi3] /first meaning/second meaning/"),
        record(3, "丙 丙 [bing3] /independent meaning/abbr. for 丁[ding1]/"),
        record(4, "丁 丁 [ding1] /a definition/"),
        record(5, "戊 戊 [wu4] /see 丁[ding1]/"),
    ])
    .unwrap();
    graph.validate_structure(5).unwrap();
    assert!(matches!(
        graph.group(1).unwrap(),
        Err(ReconciliationIssue::AbbreviationScope)
    ));
    assert!(matches!(
        graph.group(3).unwrap(),
        Err(ReconciliationIssue::UnsupportedReference)
    ));
    assert!(matches!(
        graph.group(5).unwrap(),
        Err(ReconciliationIssue::UnsupportedReference)
    ));
    assert_eq!(graph.group(2).unwrap().unwrap().members, vec![2]);
    assert_eq!(graph.group(4).unwrap().unwrap().members, vec![4]);
    assert_eq!(graph.unresolved_breakdown()["abbreviation_scope"], 1);
}

#[test]
fn ambiguous_missing_malformed_and_cyclic_abbreviations_do_not_merge() {
    let graph = Reconciliation::from_records(&[
        record(1, "甲 甲 [jia3] /abbr. for 乙/"),
        record(2, "乙 乙 [yi3] /first definition/"),
        record(3, "乙 乙 [yi4] /another definition/"),
        record(4, "丙 丙 [bing3] /abbr. of 戊[wu4]/"),
        record(5, "丁 丁 [ding1] /abbr. of 乙[yi3] extra text/"),
        record(6, "己 己 [ji3] /abbr. for 庚[geng1]/"),
        record(7, "庚 庚 [geng1] /abbr. for 己[ji3]/"),
    ])
    .unwrap();
    graph.validate_structure(7).unwrap();
    assert!(
        matches!(graph.group(1).unwrap(), Err(ReconciliationIssue::AmbiguousTarget { candidates, .. }) if candidates == &vec![2, 3])
    );
    assert!(matches!(
        graph.group(4).unwrap(),
        Err(ReconciliationIssue::MissingTarget { .. })
    ));
    assert!(matches!(
        graph.group(5).unwrap(),
        Err(ReconciliationIssue::InvalidTarget)
    ));
    assert!(matches!(
        graph.group(6).unwrap(),
        Err(ReconciliationIssue::Cycle { .. })
    ));
    assert!(matches!(
        graph.group(7).unwrap(),
        Err(ReconciliationIssue::Cycle { .. })
    ));
    assert_eq!(graph.abbreviation_count(), 0);
}

#[test]
fn independent_directional_definitions_do_not_wait_for_target_publication() {
    let graph = Reconciliation::from_records(&[
        record(1, "甲 甲 [jia3] /own definition/see also 乙[yi3]/"),
        record(2, "乙 乙 [yi3] /other definition/see also 甲[jia3]/"),
        record(3, "丙 丙 [bing3] /definition/Taiwan pr. [bing4]/"),
        record(4, "丁 丁 [ding1] /full definition/abbr. to 戊[wu4]/"),
    ])
    .unwrap();
    graph.validate_structure(4).unwrap();
    assert_eq!(graph.group_count(), 4);
    assert_eq!(graph.related_target_records(1).collect::<Vec<_>>(), vec![2]);
    assert_eq!(graph.related_target_records(2).collect::<Vec<_>>(), vec![1]);
    assert_eq!(
        graph.reference_breakdown()["taiwan_pronunciation"]["missing_target"],
        1
    );
    assert_eq!(
        graph.reference_breakdown()["abbreviated_to"]["missing_target"],
        1
    );
}

#[test]
fn conflicting_abbreviation_does_not_poison_unrelated_full_form() {
    let graph = Reconciliation::from_records(&[
        record(1, "甲 甲 [jia3] /abbr. for 乙[yi3]/"),
        record(2, "乙 乙 [yi3] /full definition/"),
        record(3, "甲 甲 [jia3] /independent meaning/"),
    ])
    .unwrap();
    graph.validate_structure(3).unwrap();
    assert!(matches!(
        graph.group(1).unwrap(),
        Err(ReconciliationIssue::SpellingConflict { .. })
    ));
    assert!(matches!(
        graph.group(3).unwrap(),
        Err(ReconciliationIssue::SpellingConflict { .. })
    ));
    assert_eq!(graph.group(2).unwrap().unwrap().members, vec![2]);
}

#[test]
fn pinned_abbreviation_requires_exact_type_reading_and_single_sense() {
    use crate::lookup::SourceIndex;
    use std::path::Path;

    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let index = SourceIndex::load(&root.join("data"), &root.join("../zipeek-db-gen/data")).unwrap();
    let graph = Reconciliation::build(&index).unwrap();
    graph.validate_structure(125_492).unwrap();
    // Independently audited against the exact pinned source snapshot.
    assert_eq!(graph.group_count(), 114_791);
    assert_eq!(graph.linked_count(), 2_391);
    assert_eq!(graph.unresolved_count(), 8_310);
    assert_eq!(graph.abbreviation_count(), 30);
    for (alias, preferred) in [(194, 35987), (227, 51068), (249, 66268)] {
        let group = graph.group(alias).unwrap().unwrap();
        assert_eq!(group.preferred, preferred);
        assert!(group.members.contains(&alias));
        assert!(group.members.contains(&preferred));
    }
    assert!(matches!(
        graph.group(159).unwrap(),
        Err(ReconciliationIssue::UnsupportedReference)
    ));
    let alias = 5934;
    let group = graph.group(alias).unwrap().unwrap();
    assert_eq!(group.preferred, 5678);
    assert_eq!(group.members, vec![5678, 5934]);
    assert!(graph.is_abbreviation(alias));
    let mut entry = json!({
        "simplified":"人力资源", "traditional":"人力資源", "pinyin":"ren2 li4 zi1 yuan2",
        "sources":[{"snapshot_id":1,"record_id":5678}], "senses":[{}],
        "forms":[{"kind":"abbreviation", "simplified":"人资", "traditional":"人資", "pinyin":"ren2 zi1",
            "sources":[{"snapshot_id":1,"record_id":5934}]}]
    });
    graph
        .validate_member_forms(&index, group.owner, &entry)
        .unwrap();
    entry["forms"][0]["kind"] = json!("variant");
    assert!(
        graph
            .validate_member_forms(&index, group.owner, &entry)
            .is_err()
    );
    entry["forms"][0]["kind"] = json!("abbreviation");
    entry["forms"][0]["pinyin"] = json!("ren2 zi4");
    assert!(
        graph
            .validate_member_forms(&index, group.owner, &entry)
            .is_err()
    );
    entry["forms"][0]["pinyin"] = json!("ren2 zi1");
    entry["senses"] = json!([{}, {}]);
    assert!(
        graph
            .validate_member_forms(&index, group.owner, &entry)
            .is_err()
    );
}

#[test]
fn self_match_with_definition_resolves_but_self_only_is_a_cycle() {
    let graph = Reconciliation::from_records(&[
        record(1, "㟁 岸 [an4] /variant of 岸[an4]/"),
        record(2, "岸 岸 [an4] /bank; shore; beach; coast/"),
        record(3, "甲 甲 [jia3] /variant of 甲[jia3]/"),
        record(4, "甲 甲 [jia3] /variant of 甲[jia3]/"),
    ])
    .unwrap();
    graph.validate_structure(4).unwrap();
    let group = graph.group(1).unwrap().unwrap();
    assert_eq!(group.owner, 1);
    assert_eq!(group.preferred, 2);
    assert_eq!(group.members, vec![1, 2]);
    assert!(matches!(
        graph.group(3).unwrap(),
        Err(ReconciliationIssue::Cycle { record_id: 3 })
    ));
    assert!(matches!(
        graph.group(4).unwrap(),
        Err(ReconciliationIssue::Cycle { record_id: 3 })
    ));
}

#[test]
fn distinct_alias_candidates_with_the_same_terminal_share_one_owner() {
    let mut records = vec![
        record(1, "甲 甲 [jia3] /variant of 乙[jia3]/"),
        record(2, "丙 乙 [jia3] /variant of 丁[jia3]/"),
        record(3, "戊 乙 [jia3] /old variant of 丁[jia3]/"),
        record(4, "丁 丁 [jia3] /a definition/"),
    ];
    let graph = Reconciliation::from_records(&records).unwrap();
    graph.validate_structure(4).unwrap();
    let group = graph.group(1).unwrap().unwrap();
    assert_eq!(group.preferred, 4);
    assert_eq!(group.members, vec![1, 2, 3, 4]);
    assert_eq!(graph.related_target_records(1).collect::<Vec<_>>(), vec![4]);
    records.reverse();
    assert_eq!(
        graph.digest().unwrap(),
        Reconciliation::from_records(&records)
            .unwrap()
            .digest()
            .unwrap()
    );
}

#[test]
fn ambiguous_candidates_with_unresolved_branch_do_not_merge() {
    let graph = Reconciliation::from_records(&[
        record(1, "甲 甲 [jia3] /variant of 乙[jia3]/"),
        record(2, "丙 乙 [jia3] /variant of 丁[jia3]/"),
        record(3, "戊 乙 [jia3] /variant of 己[jia3]/"),
        record(4, "丁 丁 [jia3] /definition/"),
    ])
    .unwrap();
    graph.validate_structure(4).unwrap();
    assert!(
        matches!(graph.group(1).unwrap(), Err(ReconciliationIssue::AmbiguousTarget { candidates, .. }) if candidates == &vec![2, 3])
    );
}

#[test]
fn mixed_variant_target_does_not_erase_independent_meanings() {
    let graph = Reconciliation::from_records(&[
        record(1, "㒺 罔 [wang3] /old variant of 罔[wang3]/"),
        record(
            2,
            "罔 罔 [wang3] /to deceive/there is none/old variant of 網|网[wang3]/",
        ),
        record(3, "網 网 [wang3] /net/"),
    ])
    .unwrap();
    graph.validate_structure(3).unwrap();
    assert!(matches!(
        graph.group(1).unwrap(),
        Err(ReconciliationIssue::UnsupportedReference)
    ));
    assert!(matches!(
        graph.group(2).unwrap(),
        Err(ReconciliationIssue::UnsupportedReference)
    ));
    assert_eq!(graph.group(3).unwrap().unwrap().members, vec![3]);
    assert_eq!(graph.related_target_records(1).collect::<Vec<_>>(), vec![2]);
}

#[test]
fn ambiguous_orthographic_candidates_do_not_bypass_abbreviation_scope() {
    let graph = Reconciliation::from_records(&[
        record(1, "甲 甲 [jia3] /variant of 乙[jia3]/"),
        record(2, "丙 乙 [jia3] /abbr. of 丁[ding1]/"),
        record(3, "戊 乙 [jia3] /abbr. of 丁[ding1]/"),
        record(4, "丁 丁 [ding1] /definition/"),
    ])
    .unwrap();
    graph.validate_structure(4).unwrap();
    assert!(matches!(
        graph.group(1).unwrap(),
        Err(ReconciliationIssue::AmbiguousTarget { .. })
    ));
    assert_eq!(graph.group(4).unwrap().unwrap().preferred, 4);
}
