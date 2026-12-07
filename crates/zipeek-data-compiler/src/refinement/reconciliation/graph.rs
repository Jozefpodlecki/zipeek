use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::lookup::{SourceIndex, SourceRecord, numeric};

use super::{ReconciliationError, ReconciliationIssue};

type RecordId = u32;
type Spelling = (String, String);
type DuplicateKey = (String, String, String, Vec<String>);

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EntityGroup {
    pub owner: RecordId,
    pub preferred: RecordId,
    pub members: Vec<RecordId>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Disposition {
    Group(RecordId),
    Unresolved(ReconciliationIssue),
}

#[derive(Debug)]
enum Node {
    Definition,
    Redirect(RecordId),
    Unresolved(ReconciliationIssue),
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Reconciliation {
    groups: BTreeMap<RecordId, EntityGroup>,
    dispositions: BTreeMap<RecordId, Disposition>,
}

fn identity(record: &SourceRecord) -> Result<(&str, &str, &str), ReconciliationError> {
    let missing = || ReconciliationError::InvalidRecord { record_id: record.record_id };
    let simplified = record.value["simplified"].as_str().ok_or_else(missing)?;
    let traditional = record.value["traditional"].as_str().ok_or_else(missing)?;
    let reading = record.pinyin.first().ok_or_else(missing)?;
    if simplified.is_empty() || traditional.is_empty() || reading.is_empty() {
        return Err(missing());
    }
    Ok((simplified, traditional, reading))
}

fn duplicate_key(record: &SourceRecord) -> Result<DuplicateKey, ReconciliationError> {
    let (simplified, traditional, reading) = identity(record)?;
    let mut glosses = record.value["glosses"].as_array()
        .and_then(|values| values.iter().map(Value::as_str).collect::<Option<Vec<_>>>())
        .ok_or(ReconciliationError::InvalidRecord { record_id: record.record_id })?;
    if glosses.is_empty() || glosses.iter().any(|gloss| gloss.trim().is_empty()) {
        return Err(ReconciliationError::InvalidRecord { record_id: record.record_id });
    }
    glosses.sort_unstable();
    glosses.dedup();
    Ok((simplified.to_owned(), traditional.to_owned(), reading.to_owned(), glosses.into_iter().map(str::to_owned).collect()))
}

fn variant_target(record: &SourceRecord, reading: &str) -> Result<Option<(String, Option<String>, String)>, ReconciliationIssue> {
    if record.references.is_empty() {
        return Ok(None);
    }
    let [reference] = record.references.as_slice() else {
        return Err(ReconciliationIssue::UnsupportedReference);
    };
    if record.value["glosses"].as_array().map(Vec::len) != Some(1) {
        return Err(ReconciliationIssue::UnsupportedReference);
    }
    if !reference.kind.is_orthographic_variant() {
        return Err(ReconciliationIssue::UnsupportedReference);
    }
    let annotation = reference.annotation.strip_prefix(reference.kind.prefix()).ok_or(ReconciliationIssue::InvalidTarget)?.trim();
    let (forms, target_reading) = match annotation.split_once('[') {
        Some((forms, tail)) => {
            let target = tail.strip_suffix(']').ok_or(ReconciliationIssue::InvalidTarget)?;
            (forms.trim(), numeric(target))
        }
        None => (annotation, numeric(reading)),
    };
    let reading = numeric(reading);
    if reading != target_reading {
        return Err(ReconciliationIssue::DifferentReading { reading, target_reading });
    }
    if forms.is_empty() || forms.chars().any(char::is_whitespace) || forms.contains(']') {
        return Err(ReconciliationIssue::InvalidTarget);
    }
    let (target, traditional) = match forms.split_once('|') {
        Some((traditional, simplified)) if !traditional.is_empty() && !simplified.is_empty() && !simplified.contains('|') =>
            (simplified.to_owned(), Some(traditional.to_owned())),
        Some(_) => return Err(ReconciliationIssue::InvalidTarget),
        None => (forms.to_owned(), None),
    };
    Ok(Some((target, traditional, target_reading)))
}

fn resolve_node(
    record: &SourceRecord,
    reading: &str,
    by_spelling: &BTreeMap<Spelling, BTreeSet<RecordId>>,
    records: &BTreeMap<RecordId, &SourceRecord>,
) -> Node {
    let (target, traditional, reading) = match variant_target(record, reading) {
        Ok(None) => return Node::Definition,
        Ok(Some(target)) => target,
        Err(issue) => return Node::Unresolved(issue),
    };
    let candidates: Vec<_> = by_spelling.get(&(target.clone(), reading.clone())).into_iter().flatten().copied()
        .filter(|id| traditional.as_ref().is_none_or(|traditional| {
            records.get(id).is_some_and(|record| record.value["traditional"].as_str() == Some(traditional.as_str())
                && record.value["simplified"].as_str() == Some(target.as_str()))
        })).collect();
    match candidates.as_slice() {
        [id] => Node::Redirect(*id),
        [] => Node::Unresolved(ReconciliationIssue::MissingTarget { target, reading }),
        _ => Node::Unresolved(ReconciliationIssue::AmbiguousTarget { target, reading, candidates }),
    }
}

fn terminals(nodes: &BTreeMap<RecordId, Node>) -> Result<BTreeMap<RecordId, Disposition>, ReconciliationError> {
    let mut resolved = BTreeMap::new();
    for &start in nodes.keys() {
        if resolved.contains_key(&start) {
            continue;
        }
        let mut path = Vec::new();
        let mut seen = BTreeSet::new();
        let mut cursor = start;
        let outcome = loop {
            if let Some(outcome) = resolved.get(&cursor) {
                break match outcome {
                    Disposition::Group(root) => Disposition::Group(*root),
                    Disposition::Unresolved(_) => Disposition::Unresolved(ReconciliationIssue::UnresolvedTarget { record_id: cursor }),
                };
            }
            if !seen.insert(cursor) {
                break Disposition::Unresolved(ReconciliationIssue::Cycle { record_id: cursor });
            }
            path.push(cursor);
            match nodes.get(&cursor).ok_or(ReconciliationError::MissingDisposition { record_id: cursor })? {
                Node::Definition => break Disposition::Group(cursor),
                Node::Redirect(next) => cursor = *next,
                Node::Unresolved(issue) => break Disposition::Unresolved(issue.clone()),
            }
        };
        for id in path {
            resolved.insert(id, outcome.clone());
        }
    }
    Ok(resolved)
}

impl Reconciliation {
    pub fn build(index: &SourceIndex) -> Result<Self, ReconciliationError> {
        Self::from_records(index.cedict_records())
    }

    pub fn from_records(records: &[SourceRecord]) -> Result<Self, ReconciliationError> {
        let mut records = records.iter().collect::<Vec<_>>();
        records.sort_by_key(|record| record.record_id);
        let mut duplicates = BTreeMap::new();
        let mut representatives = BTreeMap::new();
        let mut by_spelling: BTreeMap<Spelling, BTreeSet<RecordId>> = BTreeMap::new();
        let mut by_id = BTreeMap::new();
        for &record in &records {
            let (simplified, traditional, reading) = identity(record)?;
            let key = duplicate_key(record)?;
            let representative = *duplicates.entry(key).or_insert(record.record_id);
            representatives.insert(record.record_id, representative);
            if by_id.insert(record.record_id, record).is_some() {
                return Err(ReconciliationError::InvalidRecord { record_id: record.record_id });
            }
            for form in [simplified, traditional] {
                by_spelling.entry((form.to_owned(), numeric(reading))).or_default().insert(representative);
            }
        }
        let mut nodes = BTreeMap::new();
        for &record in &records {
            if representatives.get(&record.record_id) == Some(&record.record_id) {
                let (_, _, reading) = identity(record)?;
                nodes.insert(record.record_id, resolve_node(record, reading, &by_spelling, &by_id));
            }
        }
        let mut resolved = terminals(&nodes)?;
        let mut conflicts = BTreeMap::new();
        for ((form, reading), ids) in &by_spelling {
            let roots: BTreeSet<_> = ids.iter().map(|id| match resolved.get(id) {
                Some(Disposition::Group(root)) => *root,
                _ => *id,
            }).collect();
            if roots.len() > 1 {
                for root in roots {
                    conflicts.entry(root).or_insert_with(|| ReconciliationIssue::SpellingConflict { form: form.clone(), reading: reading.clone() });
                }
            }
        }
        for outcome in resolved.values_mut() {
            if let Disposition::Group(root) = outcome {
                if let Some(issue) = conflicts.get(root) {
                    *outcome = Disposition::Unresolved(issue.clone());
                }
            }
        }
        let mut members: BTreeMap<RecordId, Vec<RecordId>> = BTreeMap::new();
        let mut dispositions = BTreeMap::new();
        for (id, representative) in representatives {
            match resolved.get(&representative).ok_or(ReconciliationError::MissingDisposition { record_id: id })? {
                Disposition::Group(root) => members.entry(*root).or_default().push(id),
                Disposition::Unresolved(issue) => { dispositions.insert(id, Disposition::Unresolved(issue.clone())); }
            }
        }
        let mut groups = BTreeMap::new();
        for (preferred, members) in members {
            let owner = *members.first().ok_or(ReconciliationError::MissingDisposition { record_id: preferred })?;
            for &id in &members {
                dispositions.insert(id, Disposition::Group(owner));
            }
            groups.insert(owner, EntityGroup { owner, preferred, members });
        }
        let plan = Self { groups, dispositions };
        plan.log_summary();
        Ok(plan)
    }

    pub fn validate_structure(&self, record_count: u32) -> Result<(), ReconciliationError> {
        if self.dispositions.len() != record_count as usize {
            return Err(ReconciliationError::RecordCount { expected: record_count, actual: self.dispositions.len() });
        }
        let mut member_count = 0usize;
        for (&owner, group) in &self.groups {
            if group.owner != owner || group.members.first() != Some(&owner)
                || group.members.binary_search(&group.preferred).is_err()
                || !group.members.windows(2).all(|pair| pair[0] < pair[1]) {
                return Err(ReconciliationError::InvalidGroup { owner });
            }
            for &member in &group.members {
                if !matches!(self.dispositions.get(&member), Some(Disposition::Group(actual)) if *actual == owner) {
                    return Err(ReconciliationError::InvalidGroup { owner });
                }
            }
            member_count += group.members.len();
        }
        for id in 1..=record_count {
            if !self.dispositions.contains_key(&id) {
                return Err(ReconciliationError::MissingDisposition { record_id: id });
            }
        }
        if member_count + self.unresolved_count() != record_count as usize {
            return Err(ReconciliationError::RecordCount { expected: record_count, actual: member_count + self.unresolved_count() });
        }
        Ok(())
    }

    pub fn digest(&self) -> Result<String, ReconciliationError> {
        let bytes = serde_json::to_vec(self).map_err(ReconciliationError::Encode)?;
        Ok(crate::digest::sha256_hex(&bytes))
    }

    pub fn group_count(&self) -> usize {
        self.groups.len()
    }

    pub fn linked_count(&self) -> usize {
        self.groups.values().map(|group| group.members.len().saturating_sub(1)).sum()
    }

    pub fn unresolved_count(&self) -> usize {
        self.dispositions.values().filter(|outcome| matches!(outcome, Disposition::Unresolved(_))).count()
    }

    pub fn log_summary(&self) {
        tracing::info!(source_records = self.dispositions.len(), entities = self.group_count(),
            linked_records = self.linked_count(), unresolved_records = self.unresolved_count(),
            "Lexical reconciliation plan ready");
    }

    pub fn group(&self, record_id: RecordId) -> Result<Result<&EntityGroup, &ReconciliationIssue>, ReconciliationError> {
        match self.dispositions.get(&record_id).ok_or(ReconciliationError::MissingDisposition { record_id })? {
            Disposition::Group(owner) => Ok(Ok(self.groups.get(owner).ok_or(ReconciliationError::MissingDisposition { record_id })?)),
            Disposition::Unresolved(issue) => Ok(Err(issue)),
        }
    }

    pub fn validate_link(&self, record_id: RecordId, owner: RecordId) -> Result<(), ReconciliationError> {
        if self.group(record_id)?.is_ok_and(|group| group.owner == owner && record_id != owner) {
            Ok(())
        } else {
            Err(ReconciliationError::OutcomeMismatch { record_id })
        }
    }

    pub fn proposal_sources(entry: &Value) -> BTreeSet<RecordId> {
        entry["sources"].as_array().into_iter().flatten()
            .chain(entry["forms"].as_array().into_iter().flatten().flat_map(|form| form["sources"].as_array().into_iter().flatten()))
            .filter(|source| source["snapshot_id"].as_u64() == Some(1))
            .filter_map(|source| source["record_id"].as_u64().and_then(|id| u32::try_from(id).ok())).collect()
    }

    pub fn validate_member_forms(&self, index: &SourceIndex, owner: RecordId, entry: &Value) -> Result<(), ReconciliationError> {
        self.validate_provenance(owner, entry)?;
        let group = self.groups.get(&owner).ok_or(ReconciliationError::OutcomeMismatch { record_id: owner })?;
        let mut seen = BTreeSet::new();
        let mut preferred_present = false;
        for (position, form) in std::iter::once(entry).chain(entry["forms"].as_array().into_iter().flatten()).enumerate() {
            let primary = position == 0;
            let ids: Vec<_> = form["sources"].as_array().into_iter().flatten()
                .filter(|source| source["snapshot_id"].as_u64() == Some(1))
                .filter_map(|source| source["record_id"].as_u64().and_then(|id| u32::try_from(id).ok())).collect();
            if ids.is_empty() || (!primary && form["kind"].as_str() != Some("variant")) {
                return Err(ReconciliationError::FormProvenanceMismatch { owner, record_id: group.preferred });
            }
            for id in ids {
                let source = index.record(1, id).ok_or(ReconciliationError::InvalidRecord { record_id: id })?;
                let (simplified, traditional, reading) = identity(source)?;
                if !seen.insert(id) || form["simplified"].as_str() != Some(simplified)
                    || form["traditional"].as_str() != Some(traditional)
                    || form["pinyin"].as_str().is_none_or(|pinyin| numeric(pinyin) != numeric(reading)) {
                    return Err(ReconciliationError::FormProvenanceMismatch { owner, record_id: id });
                }
                if id == group.preferred {
                    preferred_present = primary;
                }
            }
        }
        if !preferred_present {
            return Err(ReconciliationError::FormProvenanceMismatch { owner, record_id: group.preferred });
        }
        Ok(())
    }

    pub fn validate_provenance(&self, owner: RecordId, entry: &Value) -> Result<(), ReconciliationError> {
        let group = self.groups.get(&owner).ok_or(ReconciliationError::OutcomeMismatch { record_id: owner })?;
        let actual = Self::proposal_sources(entry);
        if actual.iter().copied().eq(group.members.iter().copied()) {
            Ok(())
        } else {
            Err(ReconciliationError::ProvenanceMismatch { owner, expected: group.members.clone(), actual: actual.into_iter().collect() })
        }
    }
}
