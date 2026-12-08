use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;
use zipeek_data_protocol::{
    Dictionary, GrammaticalClass, LexicalEntry, LexicalEntryId, LexicalReference, SenseId,
};

use crate::{error::Result, lookup::entry_sources};

use super::{
    ClassifierError,
    source::{SNAPSHOT_ID, Spelling},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Selection {
    pub entry_id: LexicalEntryId,
    pub sense_id: SenseId,
}

pub struct Lexicon<'a> {
    entries: BTreeMap<LexicalEntryId, &'a LexicalEntry>,
    spellings: BTreeMap<Spelling, BTreeSet<Selection>>,
    classifiers: BTreeMap<Spelling, BTreeSet<Selection>>,
}

impl<'a> Lexicon<'a> {
    pub fn new(dictionary: &'a Dictionary) -> Self {
        let mut index = Self {
            entries: BTreeMap::new(),
            spellings: BTreeMap::new(),
            classifiers: BTreeMap::new(),
        };
        for entry in &dictionary.entries {
            index.entries.insert(entry.id, entry);
            index.insert(
                entry,
                Spelling::new(&entry.simplified, &entry.traditional, &entry.pinyin),
                &[],
            );
            for form in &entry.forms {
                index.insert(
                    entry,
                    Spelling::new(&form.simplified, &form.traditional, &form.pinyin),
                    &form.sense_ids,
                );
            }
        }
        index
    }

    fn insert(&mut self, entry: &LexicalEntry, spelling: Spelling, allowed: &[SenseId]) {
        for sense in &entry.senses {
            if !allowed.is_empty() && !allowed.contains(&sense.id) {
                continue;
            }
            let selection = Selection {
                entry_id: entry.id,
                sense_id: sense.id,
            };
            self.spellings
                .entry(spelling.clone())
                .or_default()
                .insert(selection);
            if sense
                .parts_of_speech
                .contains(&GrammaticalClass::Classifier)
            {
                self.classifiers
                    .entry(spelling.clone())
                    .or_default()
                    .insert(selection);
            }
        }
    }

    pub fn noun_choices(&self, spelling: &Spelling, record_id: Option<u32>) -> BTreeSet<Selection> {
        self.spellings
            .get(spelling)
            .into_iter()
            .flatten()
            .copied()
            .filter(|selection| {
                record_id.is_none_or(|record_id| {
                    self.entries.get(&selection.entry_id).is_some_and(|entry| {
                        entry_sources(entry).any(|source| {
                            source.snapshot_id.get() == SNAPSHOT_ID
                                && source.record_id.get() == record_id
                        })
                    })
                })
            })
            .collect()
    }

    pub fn classifier_choices(&self, spelling: &Spelling) -> BTreeSet<Selection> {
        self.classifiers.get(spelling).cloned().unwrap_or_default()
    }
}

pub fn apply(dictionary: &mut Dictionary, selections: &BTreeSet<(Selection, Selection)>) -> usize {
    let mut by_sense = BTreeMap::<Selection, Vec<Selection>>::new();
    for (noun, classifier) in selections {
        by_sense.entry(*noun).or_default().push(*classifier);
    }
    let mut added = 0;
    for entry in &mut dictionary.entries {
        for sense in &mut entry.senses {
            let noun = Selection {
                entry_id: entry.id,
                sense_id: sense.id,
            };
            let Some(targets) = by_sense.get(&noun) else {
                continue;
            };
            for target in targets {
                let reference = LexicalReference {
                    entry_id: target.entry_id,
                    sense_id: Some(target.sense_id),
                };
                if !sense.classifiers.contains(&reference) {
                    sense.classifiers.push(reference);
                    added += 1;
                }
            }
        }
    }
    added
}

#[derive(Serialize)]
pub struct IndexRow {
    pub noun_entry_id: LexicalEntryId,
    pub noun_sense_id: SenseId,
    pub noun_simplified: String,
    pub noun_traditional: String,
    pub noun_pinyin: String,
    pub noun_glosses: String,
    pub classifier_entry_id: LexicalEntryId,
    pub classifier_sense_id: Option<SenseId>,
    pub classifier_simplified: String,
    pub classifier_traditional: String,
    pub classifier_pinyin: String,
}

pub const INDEX_HEADERS: &[&str] = &[
    "noun_entry_id",
    "noun_sense_id",
    "noun_simplified",
    "noun_traditional",
    "noun_pinyin",
    "noun_glosses",
    "classifier_entry_id",
    "classifier_sense_id",
    "classifier_simplified",
    "classifier_traditional",
    "classifier_pinyin",
];

pub fn index_rows(dictionary: &Dictionary) -> Result<Vec<IndexRow>> {
    let entries: BTreeMap<_, _> = dictionary
        .entries
        .iter()
        .map(|entry| (entry.id, entry))
        .collect();
    let mut rows = Vec::new();
    for entry in &dictionary.entries {
        for sense in &entry.senses {
            for target in &sense.classifiers {
                let classifier =
                    entries
                        .get(&target.entry_id)
                        .ok_or(ClassifierError::UnknownIndexTarget {
                            entry_id: target.entry_id,
                        })?;
                rows.push(IndexRow {
                    noun_entry_id: entry.id,
                    noun_sense_id: sense.id,
                    noun_simplified: entry.simplified.clone(),
                    noun_traditional: entry.traditional.clone(),
                    noun_pinyin: entry.pinyin.clone(),
                    noun_glosses: sense.glosses.join("; "),
                    classifier_entry_id: classifier.id,
                    classifier_sense_id: target.sense_id,
                    classifier_simplified: classifier.simplified.clone(),
                    classifier_traditional: classifier.traditional.clone(),
                    classifier_pinyin: classifier.pinyin.clone(),
                });
            }
        }
    }
    Ok(rows)
}
