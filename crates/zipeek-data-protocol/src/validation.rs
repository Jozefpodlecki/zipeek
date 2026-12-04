use std::{
    collections::{HashMap, HashSet},
    error::Error,
    fmt,
    hash::Hash,
};

use crate::{
    CategoryId, Dictionary, EntryKind, GrammarPatternId, LexicalEntryId, LexicalReference,
    SCHEMA_VERSION, SenseId, SourceRecordId, SourceReference, SourceSnapshotId, audit_coverage,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValidationError {
    SchemaVersion(u32),
    InvalidTaxonomyVersion,
    InvalidSourceInventory(SourceSnapshotId),
    InvalidSourceRecord {
        snapshot: SourceSnapshotId,
        record: SourceRecordId,
    },
    DuplicateOmission {
        snapshot: SourceSnapshotId,
        record: SourceRecordId,
    },
    OmittedSourceReferenced {
        snapshot: SourceSnapshotId,
        record: SourceRecordId,
    },
    IdentityLedger {
        kind: &'static str,
        high_water: u32,
        allocated: usize,
    },
    MissingGrammarCatalogue,
    MissingText(&'static str),
    InvalidChecksum(&'static str),
    DuplicateId(&'static str, u32),
    DuplicateSlug(String),
    UnknownCategory(CategoryId),
    RetiredCategory(CategoryId),
    CategoryCycle(CategoryId),
    UnknownEntry(LexicalEntryId),
    UnknownSense {
        entry: LexicalEntryId,
        sense: SenseId,
    },
    UnknownGrammarPattern(GrammarPatternId),
    UnknownSource(SourceSnapshotId),
    MissingSenses(LexicalEntryId),
    MissingSources(LexicalEntryId),
    MissingMeaning(SenseId),
    DuplicateValue(&'static str),
    InvalidExpressionSubtype(LexicalEntryId),
}

impl fmt::Display for ValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid lexical dataset: {self:?}")
    }
}

impl Error for ValidationError {}

fn text(value: &str, field: &'static str) -> Result<(), ValidationError> {
    if value.trim().is_empty() {
        return Err(ValidationError::MissingText(field));
    }
    Ok(())
}

fn optional_text(value: Option<&str>, field: &'static str) -> Result<(), ValidationError> {
    if let Some(value) = value {
        text(value, field)?;
    }
    Ok(())
}

fn checksum(value: &str, field: &'static str) -> Result<(), ValidationError> {
    if value.len() != 64
        || !value
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return Err(ValidationError::InvalidChecksum(field));
    }
    Ok(())
}

fn unique<T: Eq + Hash>(values: &[T], field: &'static str) -> Result<(), ValidationError> {
    let mut seen = HashSet::new();
    if values.iter().any(|value| !seen.insert(value)) {
        return Err(ValidationError::DuplicateValue(field));
    }
    Ok(())
}

fn source(
    reference: &SourceReference,
    snapshots: &HashMap<SourceSnapshotId, u32>,
) -> Result<(), ValidationError> {
    let count = snapshots
        .get(&reference.snapshot_id)
        .ok_or(ValidationError::UnknownSource(reference.snapshot_id))?;
    if reference.record_id.get() > *count {
        return Err(ValidationError::InvalidSourceRecord {
            snapshot: reference.snapshot_id,
            record: reference.record_id,
        });
    }
    optional_text(reference.original_text.as_deref(), "source.original_text")
}

fn validate_reference(
    reference: &LexicalReference,
    entries: &HashMap<LexicalEntryId, HashSet<SenseId>>,
) -> Result<(), ValidationError> {
    let senses = entries
        .get(&reference.entry_id)
        .ok_or(ValidationError::UnknownEntry(reference.entry_id))?;
    if let Some(sense) = reference.sense_id {
        if !senses.contains(&sense) {
            return Err(ValidationError::UnknownSense {
                entry: reference.entry_id,
                sense,
            });
        }
    }
    Ok(())
}

pub fn validate_dictionary(dictionary: &Dictionary) -> Result<(), ValidationError> {
    if dictionary.schema_version != SCHEMA_VERSION {
        return Err(ValidationError::SchemaVersion(dictionary.schema_version));
    }
    if dictionary.taxonomy_version == 0 {
        return Err(ValidationError::InvalidTaxonomyVersion);
    }
    checksum(
        &dictionary.grammar_catalogue_sha256,
        "grammar_catalogue_sha256",
    )?;
    checksum(
        &dictionary.category_catalogue_sha256,
        "category_catalogue_sha256",
    )?;
    unique(&dictionary.grammar_pattern_ids, "grammar_pattern_ids")?;
    let grammar_patterns: HashSet<_> = dictionary.grammar_pattern_ids.iter().copied().collect();
    if grammar_patterns.is_empty() {
        return Err(ValidationError::MissingGrammarCatalogue);
    }
    let mut snapshots = HashMap::new();
    for snapshot in &dictionary.source_snapshots {
        if snapshots
            .insert(snapshot.id, snapshot.record_count)
            .is_some()
        {
            return Err(ValidationError::DuplicateId("source", snapshot.id.get()));
        }
        if snapshot.record_count == 0 {
            return Err(ValidationError::InvalidSourceInventory(snapshot.id));
        }
        checksum(&snapshot.sha256, "source.sha256")?;
        text(&snapshot.filename, "source.filename")?;
        text(&snapshot.attribution, "source.attribution")?;
        text(&snapshot.license, "source.license")?;
        optional_text(
            snapshot.upstream_reference.as_deref(),
            "source.upstream_reference",
        )?;
    }
    let mut categories = HashMap::new();
    let mut slugs = HashSet::new();
    for category in &dictionary.categories {
        if categories.insert(category.id, category).is_some() {
            return Err(ValidationError::DuplicateId("category", category.id.get()));
        }
        if !slugs.insert(&category.slug) {
            return Err(ValidationError::DuplicateSlug(category.slug.clone()));
        }
        text(&category.slug, "category.slug")?;
        text(&category.label, "category.label")?;
        text(&category.description, "category.description")?;
    }
    for category in &dictionary.categories {
        let mut seen = HashSet::new();
        let mut current = Some(category.id);
        while let Some(id) = current {
            if !seen.insert(id) {
                return Err(ValidationError::CategoryCycle(id));
            }
            let ancestor = categories
                .get(&id)
                .ok_or(ValidationError::UnknownCategory(id))?;
            if !category.retired && ancestor.retired {
                return Err(ValidationError::RetiredCategory(id));
            }
            current = ancestor.parent_id;
        }
    }
    let mut entry_ids = HashSet::new();
    let mut sense_ids = HashSet::new();
    let mut entries = HashMap::new();
    for id in &dictionary.retired_entry_ids {
        if !entry_ids.insert(*id) {
            return Err(ValidationError::DuplicateId("entry", id.get()));
        }
    }
    for id in &dictionary.retired_sense_ids {
        if !sense_ids.insert(*id) {
            return Err(ValidationError::DuplicateId("sense", id.get()));
        }
    }
    for entry in &dictionary.entries {
        if !entry_ids.insert(entry.id) {
            return Err(ValidationError::DuplicateId("entry", entry.id.get()));
        }
        let mut senses = HashSet::new();
        for sense in &entry.senses {
            if !sense_ids.insert(sense.id) {
                return Err(ValidationError::DuplicateId("sense", sense.id.get()));
            }
            senses.insert(sense.id);
        }
        entries.insert(entry.id, senses);
    }
    if entry_ids.len() != dictionary.entry_id_high_water as usize
        || entry_ids
            .iter()
            .any(|id| id.get() > dictionary.entry_id_high_water)
    {
        return Err(ValidationError::IdentityLedger {
            kind: "entry",
            high_water: dictionary.entry_id_high_water,
            allocated: entry_ids.len(),
        });
    }
    if sense_ids.len() != dictionary.sense_id_high_water as usize
        || sense_ids
            .iter()
            .any(|id| id.get() > dictionary.sense_id_high_water)
    {
        return Err(ValidationError::IdentityLedger {
            kind: "sense",
            high_water: dictionary.sense_id_high_water,
            allocated: sense_ids.len(),
        });
    }
    for entry in &dictionary.entries {
        text(&entry.simplified, "entry.simplified")?;
        text(&entry.traditional, "entry.traditional")?;
        if entry.kind != EntryKind::Symbol {
            text(&entry.pinyin, "entry.pinyin")?;
        }
        optional_text(entry.literal_gloss.as_deref(), "entry.literal_gloss")?;
        optional_text(entry.origin.as_deref(), "entry.origin")?;
        optional_text(entry.story.as_deref(), "entry.story")?;
        if entry.expression_subtype.is_some()
            && !matches!(
                entry.kind,
                EntryKind::Idiom | EntryKind::Proverb | EntryKind::Saying | EntryKind::FixedPhrase
            )
        {
            return Err(ValidationError::InvalidExpressionSubtype(entry.id));
        }
        if entry.senses.is_empty() {
            return Err(ValidationError::MissingSenses(entry.id));
        }
        if entry.sources.is_empty() {
            return Err(ValidationError::MissingSources(entry.id));
        }
        for reference in &entry.sources {
            source(reference, &snapshots)?;
        }
        for form in &entry.forms {
            text(&form.simplified, "form.simplified")?;
            text(&form.traditional, "form.traditional")?;
            if entry.kind != EntryKind::Symbol {
                text(&form.pinyin, "form.pinyin")?;
            }
            unique(&form.sense_ids, "form.sense_ids")?;
            for id in &form.sense_ids {
                validate_reference(
                    &LexicalReference {
                        entry_id: entry.id,
                        sense_id: Some(*id),
                    },
                    &entries,
                )?;
            }
            for reference in &form.sources {
                source(reference, &snapshots)?;
            }
        }
        for relation in &entry.relations {
            validate_reference(&relation.target, &entries)?;
        }
        for sense in &entry.senses {
            if sense.glosses.is_empty()
                && sense
                    .definition
                    .as_deref()
                    .is_none_or(|v| v.trim().is_empty())
            {
                return Err(ValidationError::MissingMeaning(sense.id));
            }
            for gloss in &sense.glosses {
                text(gloss, "sense.gloss")?;
            }
            unique(&sense.glosses, "sense.glosses")?;
            unique(&sense.parts_of_speech, "sense.parts_of_speech")?;
            unique(&sense.category_ids, "sense.category_ids")?;
            unique(&sense.qualifiers, "sense.qualifiers")?;
            unique(&sense.regions, "sense.regions")?;
            optional_text(sense.definition.as_deref(), "sense.definition")?;
            optional_text(sense.definition_zh.as_deref(), "sense.definition_zh")?;
            optional_text(sense.usage_note.as_deref(), "sense.usage_note")?;
            for region in &sense.regions {
                text(region, "sense.region")?;
            }
            for id in &sense.category_ids {
                let category = categories
                    .get(id)
                    .ok_or(ValidationError::UnknownCategory(*id))?;
                if category.retired {
                    return Err(ValidationError::RetiredCategory(*id));
                }
            }
            let mut links = HashSet::new();
            for link in &sense.grammar {
                if !grammar_patterns.contains(&link.pattern_id) {
                    return Err(ValidationError::UnknownGrammarPattern(link.pattern_id));
                }
                optional_text(link.note.as_deref(), "grammar.note")?;
                if !links.insert((link.pattern_id, link.role)) {
                    return Err(ValidationError::DuplicateValue("sense.grammar"));
                }
            }
            for reference in &sense.classifiers {
                validate_reference(reference, &entries)?;
            }
            for relation in &sense.relations {
                validate_reference(&relation.target, &entries)?;
            }
            for reference in &sense.sources {
                source(reference, &snapshots)?;
            }
            for example in &sense.examples {
                text(&example.chinese, "example.chinese")?;
                optional_text(example.english.as_deref(), "example.english")?;
                optional_text(example.pinyin.as_deref(), "example.pinyin")?;
                for reference in &example.sources {
                    source(reference, &snapshots)?;
                }
            }
        }
    }
    audit_coverage(dictionary)?;
    Ok(())
}
