use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use thiserror::Error;
use zipeek_data_protocol::{
    FormKind, LexicalForm, SourceRecordId, SourceReference, SourceSnapshotId,
};

use super::super::reconciliation::{Reconciliation, ReconciliationError, ReconciliationIssue};
use super::super::workflow::{PendingReason, Stage};
use crate::{
    error::Result,
    lookup::{HskError, HskEvidence, SourceIndex, SourceRecord, numeric},
};

#[derive(Clone, Debug, Serialize, Deserialize, Error)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum DeferralReason {
    #[error(
        "earlier model rejection requires editorial classification; diagnostics remain in the original workspace"
    )]
    UnclassifiedModelRejection,
    #[error("lexical reconciliation: {issue}")]
    Reconciliation { issue: ReconciliationIssue },
    #[error("planned lexical group requires editorial review: {issue}")]
    GroupReview { issue: ReconciliationIssue },
    #[error("conflicting HSK evidence needs review for records {records:?}")]
    HskEvidence { records: Vec<u32> },
    #[error("editorial model decision: {note}")]
    ModelDecision { note: String },
    #[error("model draft repair exhausted at {stage:?}: {reason:?}")]
    ModelRepairExhausted { stage: Stage, reason: PendingReason },
}

impl DeferralReason {
    pub fn matches_group_owner(
        &self,
        reconciliation: &Reconciliation,
        record_id: u32,
    ) -> Result<bool> {
        let valid = match reconciliation.group(record_id)? {
            Err(expected) => matches!(self, Self::Reconciliation { issue } if issue == expected),
            Ok(group) if group.owner == record_id => match self {
                Self::Reconciliation { .. } => false,
                Self::GroupReview {
                    issue: ReconciliationIssue::AbbreviationScope,
                } => group
                    .members
                    .iter()
                    .any(|id| reconciliation.is_abbreviation(*id)),
                _ => true,
            },
            Ok(_) => false,
        };
        Ok(valid && self.is_valid())
    }

    pub fn is_valid(&self) -> bool {
        match self {
            Self::Reconciliation { .. } | Self::UnclassifiedModelRejection => true,
            Self::GroupReview { issue } => matches!(
                issue,
                ReconciliationIssue::AbbreviationScope
                    | ReconciliationIssue::ExistingCoverage
                    | ReconciliationIssue::ExistingCanonical
            ),
            Self::ModelRepairExhausted { stage, reason } => {
                *stage == Stage::Lexical
                    && matches!(
                        reason,
                        PendingReason::ModelRepairExhausted
                            | PendingReason::EmptyCompletion
                            | PendingReason::OutputLimit
                    )
            }
            Self::HskEvidence { records } => {
                records.len() > 1 && records.iter().all(|record| *record > 0)
            }
            Self::ModelDecision { note } => !note.trim().is_empty(),
        }
    }
}

impl From<ReconciliationIssue> for DeferralReason {
    fn from(issue: ReconciliationIssue) -> Self {
        Self::Reconciliation { issue }
    }
}

#[derive(Debug)]
pub enum Plan {
    Accounted,
    Linked { owner: u32 },
    Deferred(DeferralReason),
    Generate(Box<Seed>),
}

#[derive(Debug, Serialize)]
pub struct SourceMatches {
    pub count: usize,
    pub first_record_ids: Vec<u32>,
}

#[derive(Debug)]
pub struct Seed {
    pub record: SourceRecord,
    pub group_records: Vec<SourceRecord>,
    pub reference_targets: Vec<SourceRecord>,
    pub simplified: String,
    pub traditional: String,
    pub pinyin: String,
    pub forms: Vec<LexicalForm>,
    pub primary_sources: Vec<SourceReference>,
    pub hsk: Option<HskEvidence>,
    pub matches: BTreeMap<u32, SourceMatches>,
}

fn source_reference(record: &SourceRecord) -> Result<SourceReference> {
    Ok(SourceReference {
        snapshot_id: SourceSnapshotId::new(record.snapshot_id)?,
        record_id: SourceRecordId::new(record.record_id)?,
        original_text: None,
    })
}

fn identity(record: &SourceRecord) -> Result<(&str, &str, &str)> {
    let invalid = || ReconciliationError::InvalidRecord {
        record_id: record.record_id,
    };
    Ok((
        record.value["simplified"].as_str().ok_or_else(invalid)?,
        record.value["traditional"].as_str().ok_or_else(invalid)?,
        record.pinyin.first().ok_or_else(invalid)?,
    ))
}

pub fn plan(index: &SourceIndex, reconciliation: &Reconciliation, ordinal: u32) -> Result<Plan> {
    if index.accounted_cedict().contains(&ordinal) {
        return Ok(Plan::Accounted);
    }
    let group = match reconciliation.group(ordinal)? {
        Ok(group) => group,
        Err(issue) => return Ok(Plan::Deferred(issue.clone().into())),
    };
    if group.owner != ordinal {
        return Ok(Plan::Linked { owner: group.owner });
    }
    if group
        .members
        .iter()
        .any(|id| index.accounted_cedict().contains(id))
    {
        return Ok(Plan::Deferred(DeferralReason::GroupReview {
            issue: ReconciliationIssue::ExistingCoverage,
        }));
    }
    tracing::info!(
        owner = group.owner,
        preferred_record = group.preferred,
        source_members = group.members.len(),
        "Planning reconciled lexical entity"
    );
    let record = index
        .record(1, group.preferred)
        .ok_or(ReconciliationError::InvalidRecord {
            record_id: group.preferred,
        })?;
    let (simplified, traditional, pinyin) = identity(record)?;
    let preferred_key = (simplified, traditional, numeric(pinyin));
    let mut primary_sources = Vec::new();
    let mut variants: BTreeMap<(String, String, String), LexicalForm> = BTreeMap::new();
    let mut group_records = Vec::new();
    for &id in &group.members {
        let member = index
            .record(1, id)
            .ok_or(ReconciliationError::InvalidRecord { record_id: id })?;
        let (simplified, traditional, pinyin) = identity(member)?;
        let reading = numeric(pinyin);
        if [simplified, traditional].iter().any(|query| {
            index.curated(query).iter().any(|entry| {
                std::iter::once((&entry.simplified, &entry.traditional, &entry.pinyin))
                    .chain(
                        entry
                            .forms
                            .iter()
                            .map(|form| (&form.simplified, &form.traditional, &form.pinyin)),
                    )
                    .any(|(a, b, pronunciation)| {
                        [simplified, traditional]
                            .iter()
                            .any(|name| *name == a.as_str() || *name == b.as_str())
                            && numeric(pronunciation) == reading
                    })
            })
        }) {
            return Ok(Plan::Deferred(DeferralReason::GroupReview {
                issue: ReconciliationIssue::ExistingCanonical,
            }));
        }
        let source = source_reference(member)?;
        if (simplified, traditional, &reading)
            == (preferred_key.0, preferred_key.1, &preferred_key.2)
        {
            primary_sources.push(source);
        } else {
            let kind = if reconciliation.is_abbreviation(id) {
                FormKind::Abbreviation
            } else {
                FormKind::Variant
            };
            let form = variants
                .entry((simplified.to_owned(), traditional.to_owned(), reading))
                .or_insert_with(|| LexicalForm {
                    kind,
                    simplified: simplified.to_owned(),
                    traditional: traditional.to_owned(),
                    pinyin: pinyin.to_owned(),
                    sense_ids: Vec::new(),
                    sources: Vec::new(),
                    hsk: None,
                });
            if form.kind != kind {
                return Ok(Plan::Deferred(DeferralReason::GroupReview {
                    issue: ReconciliationIssue::AbbreviationScope,
                }));
            }
            form.sources.push(source);
        }
        if id != group.preferred {
            group_records.push(member.clone());
        }
    }
    let hsk = match index.hsk_evidence(simplified, traditional, pinyin) {
        Ok(evidence) => evidence,
        Err(HskError::ConflictingEvidence { records, .. }) => {
            return Ok(Plan::Deferred(DeferralReason::HskEvidence { records }));
        }
        Err(error) => return Err(error.into()),
    };
    let mut forms: Vec<_> = variants.into_values().collect();
    for form in &mut forms {
        match index.hsk_evidence(&form.simplified, &form.traditional, &form.pinyin) {
            Ok(Some(evidence)) => {
                if evidence.membership.hsk2.is_some() || evidence.membership.hsk3.is_some() {
                    form.hsk = Some(evidence.membership);
                }
                form.sources.extend(evidence.sources);
            }
            Ok(None) => {}
            Err(HskError::ConflictingEvidence { records, .. }) => {
                return Ok(Plan::Deferred(DeferralReason::HskEvidence { records }));
            }
            Err(error) => return Err(error.into()),
        }
        form.sources
            .sort_by_key(|source| (source.snapshot_id, source.record_id));
    }
    let mut matches = BTreeMap::new();
    let names: BTreeSet<_> = std::iter::once((simplified, traditional))
        .chain(
            forms
                .iter()
                .map(|form| (form.simplified.as_str(), form.traditional.as_str())),
        )
        .flat_map(|(a, b)| [a, b])
        .collect();
    for snapshot in 1..=5 {
        let keys: BTreeSet<_> = names
            .iter()
            .flat_map(|query| {
                index
                    .find(Some(*query), None, Some(snapshot))
                    .into_iter()
                    .map(|source| source.record_id)
            })
            .collect();
        matches.insert(
            snapshot,
            SourceMatches {
                count: keys.len(),
                first_record_ids: keys.into_iter().take(5).collect(),
            },
        );
    }
    // Source-record dependencies are satisfied by the pinned index, even if
    // the referenced lexical owner belongs to a later scheduling window.
    // These records are editorial context, never additional owned provenance.
    let target_ids: BTreeSet<_> = group
        .members
        .iter()
        .flat_map(|id| reconciliation.related_target_records(*id))
        .filter(|id| group.members.binary_search(id).is_err())
        .collect();
    let reference_targets = target_ids
        .into_iter()
        .take(8)
        .map(|id| {
            index
                .record(1, id)
                .cloned()
                .ok_or(ReconciliationError::InvalidRecord { record_id: id })
        })
        .collect::<std::result::Result<Vec<_>, _>>()?;
    Ok(Plan::Generate(Box::new(Seed {
        record: record.clone(),
        group_records,
        reference_targets,
        simplified: simplified.to_owned(),
        traditional: traditional.to_owned(),
        pinyin: pinyin.to_owned(),
        forms,
        primary_sources,
        hsk,
        matches,
    })))
}

#[cfg(test)]
mod tests {
    use super::{Plan, plan};
    use crate::{lookup::SourceIndex, refinement::reconciliation::Reconciliation};
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn pinned_fan_chu_variant_is_materialized_with_exact_form_provenance() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let index =
            SourceIndex::load(&root.join("data"), &root.join("../zipeek-db-gen/data")).unwrap();
        let graph = Reconciliation::build(&index).unwrap();
        let alias = index
            .find(Some("犯憷"), Some("fan4 chu4"), Some(1))
            .into_iter()
            .find(|record| record.value["simplified"].as_str() == Some("犯憷"))
            .unwrap()
            .record_id;
        let owner = graph.group(alias).unwrap().unwrap().owner;
        let Plan::Generate(seed) = plan(&index, &graph, owner).unwrap() else {
            panic!("expected one definition-bearing lexical group");
        };
        assert_eq!(seed.simplified, "犯怵");
        assert_eq!(seed.forms.len(), 1);
        assert_eq!(seed.forms[0].simplified, "犯憷");
        assert_eq!(seed.forms[0].sources[0].record_id.get(), alias);
        assert!(
            matches!(plan(&index, &graph, alias).unwrap(), Plan::Linked { owner: actual } if actual == owner)
        );
        let entry = json!({"simplified":seed.simplified,"traditional":seed.traditional,"pinyin":seed.pinyin,"forms":seed.forms,"sources":seed.primary_sources});
        graph.validate_member_forms(&index, owner, &entry).unwrap();
        let mut swapped = entry.clone();
        swapped["simplified"] = json!("犯憷");
        assert!(
            graph
                .validate_member_forms(&index, owner, &swapped)
                .is_err()
        );
    }
}
