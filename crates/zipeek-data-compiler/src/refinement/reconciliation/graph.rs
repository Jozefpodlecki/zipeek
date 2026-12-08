use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::lookup::{ReferenceKind, SourceIndex, SourceRecord, numeric};

use super::relationships::{self, Relationship, Resolution};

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
    Redirect {
        target: RecordId,
        abbreviation: bool,
    },
    Unresolved(ReconciliationIssue),
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Reconciliation {
    groups: BTreeMap<RecordId, EntityGroup>,
    dispositions: BTreeMap<RecordId, Disposition>,
    relationships: BTreeMap<RecordId, Vec<Relationship>>,
    abbreviations: BTreeSet<RecordId>,
}

fn identity(record: &SourceRecord) -> Result<(&str, &str, &str), ReconciliationError> {
    let missing = || ReconciliationError::InvalidRecord {
        record_id: record.record_id,
    };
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
    let mut glosses = record.value["glosses"]
        .as_array()
        .and_then(|values| values.iter().map(Value::as_str).collect::<Option<Vec<_>>>())
        .ok_or(ReconciliationError::InvalidRecord {
            record_id: record.record_id,
        })?;
    if glosses.is_empty() || glosses.iter().any(|gloss| gloss.trim().is_empty()) {
        return Err(ReconciliationError::InvalidRecord {
            record_id: record.record_id,
        });
    }
    glosses.sort_unstable();
    glosses.dedup();
    Ok((
        simplified.to_owned(),
        traditional.to_owned(),
        reading.to_owned(),
        glosses.into_iter().map(str::to_owned).collect(),
    ))
}

fn resolve_node(
    record: &SourceRecord,
    relationships: &[Relationship],
    records: &BTreeMap<RecordId, &SourceRecord>,
) -> Node {
    if relationships.is_empty() {
        return Node::Definition;
    }
    // These directional assertions do not establish shared lexical identity.
    // A definition-bearing record remains independently schedulable, even if
    // the optional relation target is unresolved. Never import target senses.
    if record.meaning_glosses().next().is_some()
        && relationships.iter().all(|reference| {
            matches!(
                reference.kind,
                ReferenceKind::AbbreviatedTo
                    | ReferenceKind::SeeAlso
                    | ReferenceKind::Pronunciation
                    | ReferenceKind::TaiwanPronunciation
            )
        })
    {
        return Node::Definition;
    }
    let [reference] = relationships else {
        return Node::Unresolved(ReconciliationIssue::UnsupportedReference);
    };
    if record.value["glosses"].as_array().map(Vec::len) != Some(1) {
        return Node::Unresolved(ReconciliationIssue::UnsupportedReference);
    }
    let abbreviation = reference.kind == ReferenceKind::Abbreviation;
    if !abbreviation && !reference.kind.is_orthographic_variant() {
        return Node::Unresolved(ReconciliationIssue::UnsupportedReference);
    }
    let target = match &reference.resolution {
        Resolution::Resolved { target_record } => *target_record,
        Resolution::Unresolved { issue } => return Node::Unresolved(issue.clone()),
    };
    if abbreviation {
        // An abbreviation is a directed attachment candidate, not an
        // orthographic equivalence. Terminal sense scope is checked after
        // resolving the entire chain, before any inference job is created.
        let Some(definition) = records.get(&target) else {
            return Node::Unresolved(ReconciliationIssue::InvalidTarget);
        };
        if target == record.record_id {
            return Node::Unresolved(ReconciliationIssue::Cycle { record_id: target });
        }
        if record
            .forms
            .iter()
            .any(|form| definition.forms.contains(form))
        {
            return Node::Unresolved(ReconciliationIssue::AbbreviationScope);
        }
    }
    Node::Redirect {
        target,
        abbreviation,
    }
}

fn terminals(
    nodes: &BTreeMap<RecordId, Node>,
) -> Result<(BTreeMap<RecordId, Disposition>, BTreeSet<RecordId>), ReconciliationError> {
    let mut resolved = BTreeMap::new();
    let mut abbreviations = BTreeSet::new();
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
                    Disposition::Unresolved(_) => {
                        Disposition::Unresolved(ReconciliationIssue::UnresolvedTarget {
                            record_id: cursor,
                        })
                    }
                };
            }
            if !seen.insert(cursor) {
                break Disposition::Unresolved(ReconciliationIssue::Cycle { record_id: cursor });
            }
            path.push(cursor);
            match nodes
                .get(&cursor)
                .ok_or(ReconciliationError::MissingDisposition { record_id: cursor })?
            {
                Node::Definition => break Disposition::Group(cursor),
                Node::Redirect { target, .. } => cursor = *target,
                Node::Unresolved(issue) => break Disposition::Unresolved(issue.clone()),
            }
        };
        for id in path.into_iter().rev() {
            if matches!(&outcome, Disposition::Group(_))
                && matches!(nodes.get(&id), Some(Node::Redirect { target, abbreviation })
                    if *abbreviation || abbreviations.contains(target))
            {
                abbreviations.insert(id);
            }
            resolved.insert(id, outcome.clone());
        }
    }
    Ok((resolved, abbreviations))
}

fn collapse_equivalent_targets(
    nodes: &mut BTreeMap<RecordId, Node>,
    relationships: &mut BTreeMap<RecordId, Vec<Relationship>>,
    representatives: &BTreeMap<RecordId, RecordId>,
) -> Result<(BTreeMap<RecordId, Disposition>, BTreeSet<RecordId>), ReconciliationError> {
    loop {
        let (resolved, abbreviations) = terminals(nodes)?;
        let mut promotions = BTreeMap::new();
        for (&id, node) in nodes.iter() {
            let Node::Unresolved(ReconciliationIssue::AmbiguousTarget { candidates, .. }) = node
            else {
                continue;
            };
            let Some([reference]) = relationships.get(&id).map(Vec::as_slice) else {
                continue;
            };
            if !reference.kind.is_orthographic_variant() {
                continue;
            }
            let mut roots = BTreeSet::new();
            for candidate in candidates {
                match resolved.get(candidate) {
                    Some(Disposition::Group(root)) if !abbreviations.contains(candidate) => {
                        roots.insert(*root);
                    }
                    _ => {
                        roots.clear();
                        break;
                    }
                }
            }
            if roots.len() == 1
                && let Some(root) = roots.first()
            {
                promotions.insert(id, *root);
            }
        }
        if promotions.is_empty() {
            return Ok((resolved, abbreviations));
        }
        for (&id, &target) in &promotions {
            nodes.insert(
                id,
                Node::Redirect {
                    target,
                    abbreviation: false,
                },
            );
        }
        for (&id, references) in relationships.iter_mut() {
            if let Some(&target_record) = representatives.get(&id).and_then(|id| promotions.get(id))
                && let [reference] = references.as_mut_slice()
            {
                reference.resolution = Resolution::Resolved { target_record };
            }
        }
    }
}

fn block_unsafe_abbreviations(
    nodes: &mut BTreeMap<RecordId, Node>,
    resolved: &BTreeMap<RecordId, Disposition>,
    abbreviations: &BTreeSet<RecordId>,
    by_spelling: &BTreeMap<Spelling, BTreeSet<RecordId>>,
    records: &BTreeMap<RecordId, &SourceRecord>,
) -> bool {
    let mut blocked = BTreeMap::new();
    for &id in abbreviations {
        if let Some(Disposition::Group(root)) = resolved.get(&id)
            && records
                .get(root)
                .is_none_or(|record| record.meaning_glosses().count() != 1)
        {
            blocked.insert(id, ReconciliationIssue::AbbreviationScope);
        }
    }
    for ((form, reading), ids) in by_spelling {
        if !ids.iter().any(|id| abbreviations.contains(id)) {
            continue;
        }
        let roots: BTreeSet<_> = ids
            .iter()
            .map(|id| match resolved.get(id) {
                Some(Disposition::Group(root)) => *root,
                _ => *id,
            })
            .collect();
        if roots.len() > 1 || ids.iter().any(|id| !abbreviations.contains(id)) {
            // Remove uncertain alias edges before ordinary spelling-conflict
            // propagation, so an alias cannot poison an unrelated full form.
            for &id in ids.iter().filter(|id| abbreviations.contains(*id)) {
                blocked
                    .entry(id)
                    .or_insert_with(|| ReconciliationIssue::SpellingConflict {
                        form: form.clone(),
                        reading: reading.clone(),
                    });
            }
        }
    }
    let changed = !blocked.is_empty();
    for (id, issue) in blocked {
        nodes.insert(id, Node::Unresolved(issue));
    }
    changed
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
        let mut by_form: BTreeMap<String, BTreeSet<RecordId>> = BTreeMap::new();
        for &record in &records {
            let (simplified, traditional, reading) = identity(record)?;
            let key = duplicate_key(record)?;
            let representative = *duplicates.entry(key).or_insert(record.record_id);
            representatives.insert(record.record_id, representative);
            if by_id.insert(record.record_id, record).is_some() {
                return Err(ReconciliationError::InvalidRecord {
                    record_id: record.record_id,
                });
            }
            for form in [simplified, traditional] {
                by_spelling
                    .entry((form.to_owned(), numeric(reading)))
                    .or_default()
                    .insert(representative);
                by_form
                    .entry(form.to_owned())
                    .or_default()
                    .insert(representative);
            }
        }
        let mut relationships = BTreeMap::new();
        let mut nodes = BTreeMap::new();
        for &record in &records {
            let references: Vec<_> = record
                .references
                .iter()
                .map(|reference| {
                    relationships::resolve(
                        record,
                        reference,
                        representatives[&record.record_id],
                        &by_form,
                        &by_id,
                    )
                })
                .collect();
            if representatives.get(&record.record_id) == Some(&record.record_id) {
                nodes.insert(record.record_id, resolve_node(record, &references, &by_id));
            }
            if !references.is_empty() {
                relationships.insert(record.record_id, references);
            }
        }
        let (mut resolved, mut abbreviation_nodes) =
            collapse_equivalent_targets(&mut nodes, &mut relationships, &representatives)?;
        if block_unsafe_abbreviations(
            &mut nodes,
            &resolved,
            &abbreviation_nodes,
            &by_spelling,
            &by_id,
        ) {
            (resolved, abbreviation_nodes) = terminals(&nodes)?;
        }
        let mut conflicts = BTreeMap::new();
        for ((form, reading), ids) in &by_spelling {
            let roots: BTreeSet<_> = ids
                .iter()
                .map(|id| match resolved.get(id) {
                    Some(Disposition::Group(root)) => *root,
                    _ => *id,
                })
                .collect();
            if roots.len() > 1 {
                for root in roots {
                    conflicts.entry(root).or_insert_with(|| {
                        ReconciliationIssue::SpellingConflict {
                            form: form.clone(),
                            reading: reading.clone(),
                        }
                    });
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
        let mut abbreviations = BTreeSet::new();
        for (id, representative) in representatives {
            match resolved
                .get(&representative)
                .ok_or(ReconciliationError::MissingDisposition { record_id: id })?
            {
                Disposition::Group(root) => {
                    members.entry(*root).or_default().push(id);
                    if abbreviation_nodes.contains(&representative) {
                        abbreviations.insert(id);
                    }
                }
                Disposition::Unresolved(issue) => {
                    dispositions.insert(id, Disposition::Unresolved(issue.clone()));
                }
            }
        }
        let mut groups = BTreeMap::new();
        for (preferred, members) in members {
            let owner = *members
                .first()
                .ok_or(ReconciliationError::MissingDisposition {
                    record_id: preferred,
                })?;
            for &id in &members {
                dispositions.insert(id, Disposition::Group(owner));
            }
            groups.insert(
                owner,
                EntityGroup {
                    owner,
                    preferred,
                    members,
                },
            );
        }
        let plan = Self {
            groups,
            dispositions,
            relationships,
            abbreviations,
        };
        plan.log_summary();
        Ok(plan)
    }

    pub fn validate_structure(&self, record_count: u32) -> Result<(), ReconciliationError> {
        if self.dispositions.len() != record_count as usize {
            return Err(ReconciliationError::RecordCount {
                expected: record_count,
                actual: self.dispositions.len(),
            });
        }
        let mut member_count = 0usize;
        for (&owner, group) in &self.groups {
            if group.owner != owner
                || group.members.first() != Some(&owner)
                || group.members.binary_search(&group.preferred).is_err()
                || !group.members.windows(2).all(|pair| pair[0] < pair[1])
            {
                return Err(ReconciliationError::InvalidGroup { owner });
            }
            for &member in &group.members {
                if !matches!(self.dispositions.get(&member), Some(Disposition::Group(actual)) if *actual == owner)
                {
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
        for &id in &self.abbreviations {
            if !self.group(id)?.is_ok_and(|group| group.preferred != id) {
                return Err(ReconciliationError::OutcomeMismatch { record_id: id });
            }
        }
        for (&id, references) in &self.relationships {
            if !self.dispositions.contains_key(&id) || references.is_empty() {
                return Err(ReconciliationError::OutcomeMismatch { record_id: id });
            }
            for reference in references {
                if let Resolution::Resolved { target_record } = &reference.resolution
                    && !self.dispositions.contains_key(target_record)
                {
                    return Err(ReconciliationError::MissingDisposition {
                        record_id: *target_record,
                    });
                }
            }
        }
        if member_count + self.unresolved_count() != record_count as usize {
            return Err(ReconciliationError::RecordCount {
                expected: record_count,
                actual: member_count + self.unresolved_count(),
            });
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
        self.groups
            .values()
            .map(|group| group.members.len().saturating_sub(1))
            .sum()
    }

    pub fn unresolved_count(&self) -> usize {
        self.dispositions
            .values()
            .filter(|outcome| matches!(outcome, Disposition::Unresolved(_)))
            .count()
    }

    pub fn is_abbreviation(&self, record_id: RecordId) -> bool {
        self.abbreviations.contains(&record_id)
    }

    pub fn related_target_records(
        &self,
        record_id: RecordId,
    ) -> impl Iterator<Item = RecordId> + '_ {
        self.relationships
            .get(&record_id)
            .into_iter()
            .flatten()
            .filter_map(|reference| match &reference.resolution {
                Resolution::Resolved { target_record } => Some(*target_record),
                Resolution::Unresolved { .. } => None,
            })
    }

    pub fn abbreviation_count(&self) -> usize {
        self.abbreviations.len()
    }

    pub fn unresolved_breakdown(&self) -> BTreeMap<&'static str, usize> {
        let mut counts = BTreeMap::new();
        for outcome in self.dispositions.values() {
            if let Disposition::Unresolved(issue) = outcome {
                *counts.entry(issue.code()).or_insert(0) += 1;
            }
        }
        counts
    }

    pub fn reference_breakdown(&self) -> BTreeMap<&'static str, BTreeMap<&'static str, usize>> {
        let mut counts = BTreeMap::new();
        for references in self.relationships.values() {
            for reference in references {
                let outcome = match &reference.resolution {
                    Resolution::Resolved { .. } => "resolved_target",
                    Resolution::Unresolved { issue } => issue.code(),
                };
                *counts
                    .entry(reference.kind.code())
                    .or_insert_with(BTreeMap::new)
                    .entry(outcome)
                    .or_insert(0) += 1;
            }
        }
        counts
    }

    pub fn log_summary(&self) {
        tracing::info!(source_records = self.dispositions.len(), entities = self.group_count(),
            linked_records = self.linked_count(), unresolved_records = self.unresolved_count(),
            abbreviation_records = self.abbreviation_count(), unresolved_reasons = ?self.unresolved_breakdown(),
            reference_targets = ?self.reference_breakdown(),
            "Lexical reconciliation plan ready");
    }

    pub fn group(
        &self,
        record_id: RecordId,
    ) -> Result<Result<&EntityGroup, &ReconciliationIssue>, ReconciliationError> {
        match self
            .dispositions
            .get(&record_id)
            .ok_or(ReconciliationError::MissingDisposition { record_id })?
        {
            Disposition::Group(owner) => Ok(Ok(self
                .groups
                .get(owner)
                .ok_or(ReconciliationError::MissingDisposition { record_id })?)),
            Disposition::Unresolved(issue) => Ok(Err(issue)),
        }
    }

    pub fn validate_link(
        &self,
        record_id: RecordId,
        owner: RecordId,
    ) -> Result<(), ReconciliationError> {
        if self
            .group(record_id)?
            .is_ok_and(|group| group.owner == owner && record_id != owner)
        {
            Ok(())
        } else {
            Err(ReconciliationError::OutcomeMismatch { record_id })
        }
    }

    pub fn proposal_sources(entry: &Value) -> BTreeSet<RecordId> {
        entry["sources"]
            .as_array()
            .into_iter()
            .flatten()
            .chain(
                entry["forms"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .flat_map(|form| form["sources"].as_array().into_iter().flatten()),
            )
            .filter(|source| source["snapshot_id"].as_u64() == Some(1))
            .filter_map(|source| {
                source["record_id"]
                    .as_u64()
                    .and_then(|id| u32::try_from(id).ok())
            })
            .collect()
    }

    pub fn validate_member_forms(
        &self,
        index: &SourceIndex,
        owner: RecordId,
        entry: &Value,
    ) -> Result<(), ReconciliationError> {
        self.validate_provenance(owner, entry)?;
        let group = self
            .groups
            .get(&owner)
            .ok_or(ReconciliationError::OutcomeMismatch { record_id: owner })?;
        let mut seen = BTreeSet::new();
        let mut preferred_present = false;
        for (position, form) in std::iter::once(entry)
            .chain(entry["forms"].as_array().into_iter().flatten())
            .enumerate()
        {
            let primary = position == 0;
            let ids: Vec<_> = form["sources"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|source| source["snapshot_id"].as_u64() == Some(1))
                .filter_map(|source| {
                    source["record_id"]
                        .as_u64()
                        .and_then(|id| u32::try_from(id).ok())
                })
                .collect();
            if ids.is_empty() {
                return Err(ReconciliationError::FormProvenanceMismatch {
                    owner,
                    record_id: group.preferred,
                });
            }
            for id in ids {
                let source = index
                    .record(1, id)
                    .ok_or(ReconciliationError::InvalidRecord { record_id: id })?;
                let (simplified, traditional, reading) = identity(source)?;
                let abbreviation = self.is_abbreviation(id);
                let expected_kind = if abbreviation {
                    "abbreviation"
                } else {
                    "variant"
                };
                if (primary && abbreviation)
                    || (!primary && form["kind"].as_str() != Some(expected_kind))
                {
                    return Err(ReconciliationError::FormProvenanceMismatch {
                        owner,
                        record_id: id,
                    });
                }
                if abbreviation && entry["senses"].as_array().map(Vec::len) != Some(1) {
                    return Err(ReconciliationError::FormProvenanceMismatch {
                        owner,
                        record_id: id,
                    });
                }
                if !seen.insert(id)
                    || form["simplified"].as_str() != Some(simplified)
                    || form["traditional"].as_str() != Some(traditional)
                    || form["pinyin"]
                        .as_str()
                        .is_none_or(|pinyin| numeric(pinyin) != numeric(reading))
                {
                    return Err(ReconciliationError::FormProvenanceMismatch {
                        owner,
                        record_id: id,
                    });
                }
                if id == group.preferred {
                    preferred_present = primary;
                }
            }
        }
        if !preferred_present {
            return Err(ReconciliationError::FormProvenanceMismatch {
                owner,
                record_id: group.preferred,
            });
        }
        Ok(())
    }

    pub fn validate_provenance(
        &self,
        owner: RecordId,
        entry: &Value,
    ) -> Result<(), ReconciliationError> {
        let group = self
            .groups
            .get(&owner)
            .ok_or(ReconciliationError::OutcomeMismatch { record_id: owner })?;
        let actual = Self::proposal_sources(entry);
        if actual.iter().copied().eq(group.members.iter().copied()) {
            Ok(())
        } else {
            Err(ReconciliationError::ProvenanceMismatch {
                owner,
                expected: group.members.clone(),
                actual: actual.into_iter().collect(),
            })
        }
    }
}
