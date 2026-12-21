use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use crate::*;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceCoverage {
    pub snapshot_id: SourceSnapshotId,
    pub record_count: u32,
    pub reviewed: u32,
    pub pending: u32,
    pub omitted: u32,
    pub remaining: u32,
    pub first_unaccounted_record_id: Option<SourceRecordId>,
    pub first_pending_record_id: Option<SourceRecordId>,
    pub license_status: SourceLicenseStatus,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoverageAudit {
    pub sources: Vec<SourceCoverage>,
    pub pending_entries: usize,
    pub pending_sentences: usize,
    pub pending_difficulty_assessments: usize,
    pub sentences: usize,
    pub example_associations: usize,
    pub entries_without_examples: usize,
}

impl CoverageAudit {
    pub fn is_complete(&self) -> bool {
        self.pending_entries == 0
            && self.pending_sentences == 0
            && self.pending_difficulty_assessments == 0
            && self
                .sources
                .iter()
                .all(|source| source.pending == 0 && source.remaining == 0)
    }

    pub fn is_publishable(&self) -> bool {
        self.is_complete()
            && self.sources.iter().all(|source| {
                source.reviewed == 0 || source.license_status == SourceLicenseStatus::Approved
            })
    }
}

fn entry_sources(entry: &LexicalEntry) -> impl Iterator<Item = &SourceReference> {
    entry
        .sources
        .iter()
        .chain(entry.forms.iter().flat_map(|form| form.sources.iter()))
        .chain(entry.senses.iter().flat_map(|sense| sense.sources.iter()))
}

type SourceKey = (SourceSnapshotId, SourceRecordId);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum CategoryAssignmentDiagnosticKind {
    Uncategorized,
    AncestorCoassignment { ancestor: CategoryId, descendant: CategoryId },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CategoryAssignmentDiagnostic {
    pub entry_id: LexicalEntryId,
    pub sense_id: SenseId,
    pub kind: CategoryAssignmentDiagnosticKind,
    pub reviewed_entry: bool,
    pub source_records: Vec<(SourceSnapshotId, SourceRecordId)>,
}

pub fn audit_category_assignments(
    dictionary: &Dictionary,
) -> Result<Vec<CategoryAssignmentDiagnostic>, ValidationError> {
    validate_dictionary(dictionary)?;
    let parents = dictionary.categories.iter()
        .map(|category| (category.id, category.parent_id)).collect::<BTreeMap<_, _>>();
    let mut diagnostics = Vec::new();
    for entry in &dictionary.entries {
        for sense in &entry.senses {
            let source_records = entry.sources.iter().chain(&sense.sources)
                .map(|source| (source.snapshot_id, source.record_id))
                .collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>();
            let finding = |kind| CategoryAssignmentDiagnostic {
                entry_id: entry.id,
                sense_id: sense.id,
                kind,
                reviewed_entry: entry.review_status == ReviewStatus::Reviewed,
                source_records: source_records.clone(),
            };
            let assigned = sense.category_ids.iter().copied().collect::<BTreeSet<_>>();
            if assigned.is_empty() {
                diagnostics.push(finding(CategoryAssignmentDiagnosticKind::Uncategorized));
            }
            for descendant in &assigned {
                let mut parent = parents.get(descendant).copied().flatten();
                while let Some(ancestor) = parent {
                    if assigned.contains(&ancestor) {
                        diagnostics.push(finding(CategoryAssignmentDiagnosticKind::AncestorCoassignment {
                            ancestor,
                            descendant: *descendant,
                        }));
                    }
                    parent = parents.get(&ancestor).copied().flatten();
                }
            }
        }
    }
    diagnostics.sort_by_key(|item| (item.entry_id, item.sense_id, item.kind));
    Ok(diagnostics)
}

fn check_record(
    sources: &HashMap<SourceSnapshotId, SourceCoverage>,
    key: SourceKey,
) -> Result<(), ValidationError> {
    let snapshot = sources
        .get(&key.0)
        .ok_or(ValidationError::UnknownSource(key.0))?;
    if key.1.get() > snapshot.record_count {
        return Err(ValidationError::InvalidSourceRecord {
            snapshot: key.0,
            record: key.1,
        });
    }
    Ok(())
}

pub fn audit_coverage(dictionary: &Dictionary) -> Result<CoverageAudit, ValidationError> {
    let mut sources = HashMap::new();
    for snapshot in &dictionary.source_snapshots {
        if sources
            .insert(
                snapshot.id,
                SourceCoverage {
                    snapshot_id: snapshot.id,
                    record_count: snapshot.record_count,
                    reviewed: 0,
                    pending: 0,
                    omitted: 0,
                    remaining: snapshot.record_count,
                    first_unaccounted_record_id: None,
                    first_pending_record_id: None,
                    license_status: snapshot.license_status,
                },
            )
            .is_some()
        {
            return Err(ValidationError::DuplicateId("source", snapshot.id.get()));
        }
    }

    let mut referenced = HashMap::<SourceKey, bool>::new();
    let mut pending_entries = 0;
    for entry in &dictionary.entries {
        let reviewed = entry.review_status == ReviewStatus::Reviewed;
        if !reviewed {
            pending_entries += 1;
        }
        for reference in entry_sources(entry) {
            let key = (reference.snapshot_id, reference.record_id);
            check_record(&sources, key)?;
            referenced
                .entry(key)
                .and_modify(|value| *value &= reviewed)
                .or_insert(reviewed);
        }
    }

    let entries_reviewed: HashMap<_, _> = dictionary
        .entries
        .iter()
        .map(|entry| (entry.id, entry.review_status == ReviewStatus::Reviewed))
        .collect();
    let mut linked_reviewed = HashMap::new();
    for link in &dictionary.entry_example_sentences {
        let reviewed = entries_reviewed
            .get(&link.entry_id)
            .copied()
            .unwrap_or(false);
        linked_reviewed
            .entry(link.sentence_id)
            .and_modify(|value| *value &= reviewed)
            .or_insert(reviewed);
    }
    let mut reviewed_sentences = HashSet::new();
    let mut pending_sentences = 0;
    for sentence in &dictionary.example_sentences {
        let sentence_reviewed = sentence.review_status == ReviewStatus::Reviewed;
        if sentence_reviewed {
            reviewed_sentences.insert(sentence.id);
        } else {
            pending_sentences += 1;
        }
        let reviewed =
            sentence_reviewed && linked_reviewed.get(&sentence.id).copied().unwrap_or(false);
        for reference in &sentence.content.sources {
            let key = (reference.snapshot_id, reference.record_id);
            check_record(&sources, key)?;
            referenced
                .entry(key)
                .and_modify(|value| *value &= reviewed)
                .or_insert(reviewed);
        }
    }
    let entries_with_examples: HashSet<_> = dictionary
        .entry_example_sentences
        .iter()
        .filter(|link| reviewed_sentences.contains(&link.sentence_id))
        .map(|link| link.entry_id)
        .collect();
    let mut omitted = HashSet::new();
    for omission in &dictionary.omissions {
        let key = (omission.snapshot_id, omission.record_id);
        check_record(&sources, key)?;
        if omission.reason.trim().is_empty() {
            return Err(ValidationError::MissingText("omission.reason"));
        }
        if !omitted.insert(key) {
            return Err(ValidationError::DuplicateOmission {
                snapshot: key.0,
                record: key.1,
            });
        }
        if referenced.contains_key(&key) {
            return Err(ValidationError::OmittedSourceReferenced {
                snapshot: key.0,
                record: key.1,
            });
        }
        let source = sources
            .get_mut(&key.0)
            .ok_or(ValidationError::UnknownSource(key.0))?;
        source.omitted += 1;
        source.remaining -= 1;
    }
    for (&(snapshot, record), &reviewed) in &referenced {
        let source = sources
            .get_mut(&snapshot)
            .ok_or(ValidationError::UnknownSource(snapshot))?;
        if reviewed {
            source.reviewed += 1;
        } else {
            source.pending += 1;
            source.first_pending_record_id = Some(
                source
                    .first_pending_record_id
                    .map_or(record, |current| current.min(record)),
            );
        }
        source.remaining -= 1;
    }
    for source in sources.values_mut().filter(|source| source.remaining > 0) {
        source.first_unaccounted_record_id = (1..=source.record_count).find_map(|value| {
            let record = SourceRecordId::new(value).ok()?;
            let key = (source.snapshot_id, record);
            (!referenced.contains_key(&key) && !omitted.contains(&key)).then_some(record)
        });
    }
    let mut sources: Vec<_> = sources.into_values().collect();
    sources.sort_unstable_by_key(|source| source.snapshot_id);
    Ok(CoverageAudit {
        sources,
        pending_entries,
        pending_sentences,
        pending_difficulty_assessments: dictionary.difficulty.as_ref().map_or(0, |data| {
            data.assessments
                .iter()
                .filter(|assessment| assessment.review_status != ReviewStatus::Reviewed)
                .count()
        }),
        sentences: dictionary.example_sentences.len(),
        example_associations: dictionary.entry_example_sentences.len(),
        entries_without_examples: dictionary
            .entries
            .iter()
            .filter(|entry| !entries_with_examples.contains(&entry.id))
            .count(),
    })
}
