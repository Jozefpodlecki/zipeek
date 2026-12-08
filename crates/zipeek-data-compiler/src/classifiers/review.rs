use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use thiserror::Error;
use zipeek_data_protocol::{LexicalEntryId, SenseId};

use crate::error::Result as CompilerResult;

use super::{
    ClassifierError,
    links::{Lexicon, Selection},
    source::{AnnotationKey, SNAPSHOT_ID, SourceAssociation, Spelling},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Origin {
    CcCedict,
    Editorial,
    AiProposal,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Usage {
    Unspecified,
    Standard,
    Alternative,
    Colloquial,
    ContextDependent,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Decision {
    Pending,
    Accepted,
    Rejected,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReviewRow {
    pub origin: Origin,
    pub source_snapshot_id: Option<u32>,
    pub source_record_id: Option<u32>,
    pub gloss_index: Option<usize>,
    pub annotation_index: Option<usize>,
    pub classifier_index: Option<usize>,
    pub noun_simplified: String,
    pub noun_traditional: String,
    pub noun_pinyin: String,
    pub classifier_simplified: String,
    pub classifier_traditional: String,
    pub classifier_pinyin: String,
    pub source_gloss: String,
    pub annotation: String,
    pub usage: Usage,
    pub decision: Decision,
    pub noun_entry_id: Option<LexicalEntryId>,
    pub noun_sense_id: Option<SenseId>,
    pub classifier_entry_id: Option<LexicalEntryId>,
    pub classifier_sense_id: Option<SenseId>,
    pub noun_candidates: String,
    pub classifier_candidates: String,
    pub note: String,
    pub example: String,
}

pub const REVIEW_HEADERS: &[&str] = &[
    "origin",
    "source_snapshot_id",
    "source_record_id",
    "gloss_index",
    "annotation_index",
    "classifier_index",
    "noun_simplified",
    "noun_traditional",
    "noun_pinyin",
    "classifier_simplified",
    "classifier_traditional",
    "classifier_pinyin",
    "source_gloss",
    "annotation",
    "usage",
    "decision",
    "noun_entry_id",
    "noun_sense_id",
    "classifier_entry_id",
    "classifier_sense_id",
    "noun_candidates",
    "classifier_candidates",
    "note",
    "example",
];

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ReviewIssue {
    #[error(
        "source annotation coordinates are incomplete or do not identify the pinned CC-CEDICT snapshot"
    )]
    SourceCoordinates,
    #[error("source annotation does not exist in the pinned classifier catalogue")]
    MissingAnnotation,
    #[error("source annotation or its spelling, reading or gloss has been altered")]
    ChangedAnnotation,
    #[error("editorial and AI proposals must not claim CC-CEDICT coordinates or source wording")]
    ForeignCoordinates,
    #[error("accepted editorial and AI proposals require a provenance or review note")]
    MissingNote,
    #[error("context-dependent or colloquial usage requires a note explaining the context")]
    UsageContext,
    #[error("noun or classifier spelling and reading is blank")]
    BlankSpelling,
    #[error("select both a noun entry and sense and a classifier entry and sense")]
    MissingSelection,
    #[error(
        "noun selection does not match the supplied form pair, reading, sense scope or source ownership"
    )]
    NounSelection,
    #[error(
        "classifier selection does not match the supplied form pair and reading or is not a classifier sense"
    )]
    ClassifierSelection,
    #[error("duplicate accepted association with the same evidence and selected senses")]
    Duplicate,
}

fn unique(choices: &BTreeSet<Selection>) -> Option<Selection> {
    if choices.len() == 1 {
        choices.first().copied()
    } else {
        None
    }
}

fn display_choices(choices: &BTreeSet<Selection>) -> String {
    choices
        .iter()
        .map(|choice| format!("{}:{}", choice.entry_id.get(), choice.sense_id.get()))
        .collect::<Vec<_>>()
        .join(";")
}

impl ReviewRow {
    pub fn from_source(row: &SourceAssociation, lexicon: &Lexicon<'_>) -> Self {
        let nouns = lexicon.noun_choices(&row.noun(), Some(row.source_record_id));
        let classifiers = lexicon.classifier_choices(&row.classifier());
        let noun = unique(&nouns);
        let classifier = unique(&classifiers);
        Self {
            origin: Origin::CcCedict,
            source_snapshot_id: Some(row.source_snapshot_id),
            source_record_id: Some(row.source_record_id),
            gloss_index: Some(row.gloss_index),
            annotation_index: Some(row.annotation_index),
            classifier_index: Some(row.classifier_index),
            noun_simplified: row.noun_simplified.clone(),
            noun_traditional: row.noun_traditional.clone(),
            noun_pinyin: row.noun_pinyin.clone(),
            classifier_simplified: row.classifier_simplified.clone(),
            classifier_traditional: row.classifier_traditional.clone(),
            classifier_pinyin: row.classifier_pinyin.clone(),
            source_gloss: row.source_gloss.clone(),
            annotation: row.annotation.clone(),
            usage: Usage::Unspecified,
            decision: Decision::Pending,
            noun_entry_id: noun.map(|selection| selection.entry_id),
            noun_sense_id: noun.map(|selection| selection.sense_id),
            classifier_entry_id: classifier.map(|selection| selection.entry_id),
            classifier_sense_id: classifier.map(|selection| selection.sense_id),
            noun_candidates: display_choices(&nouns),
            classifier_candidates: display_choices(&classifiers),
            note: String::new(),
            example: String::new(),
        }
    }

    fn noun(&self) -> Spelling {
        Spelling::new(
            &self.noun_simplified,
            &self.noun_traditional,
            &self.noun_pinyin,
        )
    }

    fn classifier(&self) -> Spelling {
        Spelling::new(
            &self.classifier_simplified,
            &self.classifier_traditional,
            &self.classifier_pinyin,
        )
    }

    fn evidence(
        &self,
        sources: &BTreeMap<AnnotationKey, &SourceAssociation>,
    ) -> Result<Option<AnnotationKey>, ReviewIssue> {
        if self.origin == Origin::CcCedict {
            let (
                Some(SNAPSHOT_ID),
                Some(record_id),
                Some(gloss_index),
                Some(annotation_index),
                Some(classifier_index),
            ) = (
                self.source_snapshot_id,
                self.source_record_id,
                self.gloss_index,
                self.annotation_index,
                self.classifier_index,
            )
            else {
                return Err(ReviewIssue::SourceCoordinates);
            };
            let key = AnnotationKey {
                record_id,
                gloss_index,
                annotation_index,
                classifier_index,
            };
            let source = sources.get(&key).ok_or(ReviewIssue::MissingAnnotation)?;
            if self.noun() != source.noun()
                || self.classifier() != source.classifier()
                || self.source_gloss != source.source_gloss
                || self.annotation != source.annotation
            {
                return Err(ReviewIssue::ChangedAnnotation);
            }
            Ok(Some(key))
        } else {
            if self.source_snapshot_id.is_some()
                || self.source_record_id.is_some()
                || self.gloss_index.is_some()
                || self.annotation_index.is_some()
                || self.classifier_index.is_some()
                || !self.source_gloss.is_empty()
                || !self.annotation.is_empty()
            {
                return Err(ReviewIssue::ForeignCoordinates);
            }
            Ok(None)
        }
    }

    fn validate_selection(
        &self,
        lexicon: &Lexicon<'_>,
        source: Option<AnnotationKey>,
    ) -> Result<(Selection, Selection), ReviewIssue> {
        let (Some(noun_entry), Some(noun_sense), Some(classifier_entry), Some(classifier_sense)) = (
            self.noun_entry_id,
            self.noun_sense_id,
            self.classifier_entry_id,
            self.classifier_sense_id,
        ) else {
            return Err(ReviewIssue::MissingSelection);
        };
        let noun = Selection {
            entry_id: noun_entry,
            sense_id: noun_sense,
        };
        let classifier = Selection {
            entry_id: classifier_entry,
            sense_id: classifier_sense,
        };
        if !lexicon
            .noun_choices(&self.noun(), source.map(|key| key.record_id))
            .contains(&noun)
        {
            return Err(ReviewIssue::NounSelection);
        }
        if !lexicon
            .classifier_choices(&self.classifier())
            .contains(&classifier)
        {
            return Err(ReviewIssue::ClassifierSelection);
        }
        if self.origin != Origin::CcCedict && self.note.trim().is_empty() {
            return Err(ReviewIssue::MissingNote);
        }
        if matches!(self.usage, Usage::ContextDependent | Usage::Colloquial)
            && self.note.trim().is_empty()
        {
            return Err(ReviewIssue::UsageContext);
        }
        Ok((noun, classifier))
    }
}

pub struct Reviewed {
    pub selections: BTreeSet<(Selection, Selection)>,
    pub accepted: usize,
    pub pending: usize,
    pub rejected: usize,
}

pub fn validate(
    rows: &[ReviewRow],
    associations: &[SourceAssociation],
    lexicon: &Lexicon<'_>,
) -> CompilerResult<Reviewed> {
    let sources = associations.iter().map(|row| (row.key(), row)).collect();
    let mut reviewed = Reviewed {
        selections: BTreeSet::new(),
        accepted: 0,
        pending: 0,
        rejected: 0,
    };
    let mut seen = BTreeSet::new();
    for (index, row) in rows.iter().enumerate() {
        let result = (|| {
            if !row.noun().valid() || !row.classifier().valid() {
                return Err(ReviewIssue::BlankSpelling);
            }
            let source = row.evidence(&sources)?;
            match row.decision {
                Decision::Pending => reviewed.pending += 1,
                Decision::Rejected => reviewed.rejected += 1,
                Decision::Accepted => {
                    let (noun, classifier) = row.validate_selection(lexicon, source)?;
                    if !seen.insert((row.origin, source, noun, classifier)) {
                        return Err(ReviewIssue::Duplicate);
                    }
                    reviewed.selections.insert((noun, classifier));
                    reviewed.accepted += 1;
                }
            }
            Ok(())
        })();
        result.map_err(|source| ClassifierError::ReviewRow {
            row: index + 2,
            source,
        })?;
    }
    Ok(reviewed)
}
