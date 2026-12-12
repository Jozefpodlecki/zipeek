use std::collections::{BTreeMap, BTreeSet};
use std::iter;

use serde::Serialize;
use zipeek_data_protocol::{Dictionary, LexicalEntryId, SenseId};

use crate::{
    error::Result,
    lookup::{SourceIndex, entry_sources, numeric},
};

use super::reconciliation::Reconciliation;

#[derive(Debug, Serialize)]
#[serde(rename_all = "snake_case")]
enum MappingReason {
    SourceProvenance,
    ExactFormRequiresReview,
    NoSafeMatch,
    MultipleEntities,
    ConflictingExistingIdentities,
}

#[derive(Debug, Serialize)]
pub struct IdentityReview {
    existing_entry_id: LexicalEntryId,
    existing_sense_ids: Vec<SenseId>,
    candidate_source_owners: Vec<u32>,
    reason: MappingReason,
}

#[derive(Serialize)]
pub struct IdentityReviewManifest {
    version: u32,
    status: &'static str,
    mappings: Vec<IdentityReview>,
    active_replacement_authorized: bool,
}

pub fn review(
    existing: &Dictionary,
    index: &SourceIndex,
    reconciliation: &Reconciliation,
) -> Result<IdentityReviewManifest> {
    let mut mappings = Vec::with_capacity(existing.entries.len());
    for entry in &existing.entries {
        let mut owners = BTreeSet::new();
        for source in entry_sources(entry).filter(|source| source.snapshot_id.get() == 1) {
            if let Ok(group) = reconciliation.group(source.record_id.get())? {
                owners.insert(group.owner);
            }
        }
        let provenance = !owners.is_empty();
        if owners.is_empty() {
            for (simplified, traditional, reading) in
                iter::once((&entry.simplified, &entry.traditional, &entry.pinyin)).chain(
                    entry
                        .forms
                        .iter()
                        .map(|form| (&form.simplified, &form.traditional, &form.pinyin)),
                )
            {
                for record in index.find(Some(simplified), Some(reading), Some(1)) {
                    if record.value["simplified"].as_str() == Some(simplified.as_str())
                        && record.value["traditional"].as_str() == Some(traditional.as_str())
                        && record
                            .pinyin
                            .iter()
                            .any(|value| numeric(value) == numeric(reading))
                    {
                        if let Ok(group) = reconciliation.group(record.record_id)? {
                            owners.insert(group.owner);
                        }
                    }
                }
            }
        }
        let reason = match owners.len() {
            0 => MappingReason::NoSafeMatch,
            1 if provenance => MappingReason::SourceProvenance,
            1 => MappingReason::ExactFormRequiresReview,
            _ => MappingReason::MultipleEntities,
        };
        mappings.push(IdentityReview {
            existing_entry_id: entry.id,
            existing_sense_ids: entry.senses.iter().map(|sense| sense.id).collect(),
            candidate_source_owners: owners.into_iter().collect(),
            reason,
        });
    }
    let mut claimed = BTreeMap::<u32, usize>::new();
    for mapping in &mappings {
        for owner in &mapping.candidate_source_owners {
            *claimed.entry(*owner).or_default() += 1;
        }
    }
    for mapping in &mut mappings {
        if mapping
            .candidate_source_owners
            .iter()
            .any(|owner| claimed.get(owner).is_some_and(|count| *count > 1))
        {
            mapping.reason = MappingReason::ConflictingExistingIdentities;
        }
    }
    Ok(IdentityReviewManifest {
        version: 1,
        status: "requires_editorial_identity_adjudication",
        mappings,
        active_replacement_authorized: false,
    })
}
