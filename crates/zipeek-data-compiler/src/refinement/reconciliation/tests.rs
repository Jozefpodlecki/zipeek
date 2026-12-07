use serde_json::json;

use crate::lookup::{SourceRecord, cedict};

use super::{Reconciliation, ReconciliationIssue};

fn record(id: u32, text: &str) -> SourceRecord {
    cedict(text, id).unwrap()
}

#[test]
fn explicit_variant_has_one_owner_and_complete_provenance() {
    let graph = Reconciliation::from_records(&[
        record(72283, "犯怵 犯怵 [fan4 chu4] /to be afraid/to feel nervous/"),
        record(72286, "犯憷 犯憷 [fan4 chu4] /variant of 犯怵[fan4 chu4]/"),
    ]).unwrap();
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
    assert!(graph.validate_provenance(72283, &json!({"sources":entry["sources"]})).is_err());
    assert!(graph.validate_provenance(72286, &entry).is_err());
}

#[test]
fn forward_reference_and_chain_schedule_earliest_member_but_keep_definition() {
    let graph = Reconciliation::from_records(&[
        record(1, "甲 甲 [jia3] /variant of 乙[jia3]/"),
        record(2, "乙 乙 [jia3] /old variant of 丙[jia3]/"),
        record(3, "丙 丙 [jia3] /a definition/"),
    ]).unwrap();
    graph.validate_structure(3).unwrap();
    let group = graph.group(1).unwrap().unwrap();
    assert_eq!(group.owner, 1);
    assert_eq!(group.preferred, 3);
    assert_eq!(group.members, vec![1, 2, 3]);
    assert_eq!(graph.linked_count(), 2);
    graph.validate_link(3, 1).unwrap();
    assert!(graph.validate_link(1, 3).is_err());
    let restored: Reconciliation = serde_json::from_slice(&serde_json::to_vec(&graph).unwrap()).unwrap();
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
    ]).unwrap();
    graph.validate_structure(5).unwrap();
    assert_eq!(graph.group(2).unwrap().unwrap().members, vec![1, 2]);
    assert!(matches!(graph.group(3).unwrap(), Err(ReconciliationIssue::SpellingConflict { .. })));
    assert!(matches!(graph.group(4).unwrap(), Err(ReconciliationIssue::SpellingConflict { .. })));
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
        record(6, "庚 庚 [geng1] /an independent sense/variant of 丁[geng1]/"),
        record(7, "辛 辛 [xin1] /see 丁[ding1]/"),
    ]).unwrap();
    graph.validate_structure(7).unwrap();
    assert!(matches!(graph.group(1).unwrap(), Err(ReconciliationIssue::Cycle { .. })));
    assert!(matches!(graph.group(2).unwrap(), Err(ReconciliationIssue::Cycle { .. })));
    assert!(matches!(graph.group(3).unwrap(), Err(ReconciliationIssue::DifferentReading { .. })));
    assert!(matches!(graph.group(5).unwrap(), Err(ReconciliationIssue::MissingTarget { .. })));
    assert!(matches!(graph.group(6).unwrap(), Err(ReconciliationIssue::UnsupportedReference)));
    assert!(matches!(graph.group(7).unwrap(), Err(ReconciliationIssue::UnsupportedReference)));
}

#[test]
fn ambiguous_target_is_not_selected_by_source_order() {
    let graph = Reconciliation::from_records(&[
        record(1, "甲 甲 [jia3] /variant of 乙[jia3]/"),
        record(2, "乙 乙 [jia3] /one definition/"),
        record(3, "乙 乙 [jia3] /another definition/"),
    ]).unwrap();
    assert!(matches!(graph.group(1).unwrap(), Err(ReconciliationIssue::AmbiguousTarget { candidates, .. }) if candidates == &vec![2, 3]));
}

#[test]
fn duplicate_ownership_does_not_depend_on_input_iteration_order() {
    let mut records = vec![
        record(1, "甲 甲 [jia3] /first/one/"),
        record(2, "甲 甲 [jia3] /one/first/"),
        record(3, "乙 乙 [jia3] /variant of 甲[jia3]/"),
    ];
    let expected = Reconciliation::from_records(&records).unwrap().digest().unwrap();
    records.reverse();
    let graph = Reconciliation::from_records(&records).unwrap();
    assert_eq!(graph.digest().unwrap(), expected);
    assert_eq!(graph.group(3).unwrap().unwrap().preferred, 1);
}
