use crate::difficulty::DifficultyDataset;
use crate::visual::VisualDataset;
use crate::{
    CategoryId, EntryExampleSentence, ExampleSentence, ExampleSentenceId, GrammarPatternId,
    LexicalEntryId, SenseId, SourceRecordId, SourceSnapshotId,
};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(i32)]
#[serde(rename_all = "snake_case")]
pub enum EntryKind {
    Word = 1,
    Term = 2,
    Idiom = 3,
    Proverb = 4,
    Saying = 5,
    FixedPhrase = 6,
    NamedEntity = 7,
    InterjectionExpression = 8,
    Symbol = 9,
    Morpheme = 10,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(i32)]
#[serde(rename_all = "snake_case")]
pub enum ExpressionSubtype {
    Chengyu = 1,
    Yanyu = 2,
    Xiehouyu = 3,
    Guanyongyu = 4,
    Suyu = 5,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(i32)]
#[serde(rename_all = "snake_case")]
pub enum FormKind {
    Abbreviation = 1,
    Variant = 2,
    AlternativeReading = 3,
    FullForm = 4,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(i32)]
#[serde(rename_all = "snake_case")]
pub enum GrammaticalClass {
    Noun = 1,
    ProperNoun = 2,
    Verb = 3,
    Adjective = 4,
    Adverb = 5,
    Pronoun = 6,
    Numeral = 7,
    Classifier = 8,
    Preposition = 9,
    Conjunction = 10,
    Particle = 11,
    Auxiliary = 12,
    Interjection = 13,
    Onomatopoeia = 14,
    Localizer = 15,
    TimeWord = 16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(i32)]
#[serde(rename_all = "snake_case")]
pub enum UsageQualifier {
    Literal = 1,
    Figurative = 2,
    Literary = 3,
    Formal = 4,
    Colloquial = 5,
    Slang = 6,
    InternetSlang = 7,
    Vulgar = 8,
    Humorous = 9,
    Euphemistic = 10,
    Derogatory = 11,
    Archaic = 12,
    Obsolete = 13,
    Historical = 14,
    Honorific = 15,
    Humble = 16,
    Polite = 17,
    Dialectal = 18,
    Loanword = 19,
    Transliteration = 20,
    BoundForm = 21,
    Prefix = 22,
    Suffix = 23,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(i32)]
#[serde(rename_all = "snake_case")]
pub enum GrammarRole {
    Predicate = 1,
    Preposition = 2,
    AspectMarker = 3,
    Particle = 4,
    Auxiliary = 5,
    Conjunction = 6,
    FixedComponent = 7,
    SlotFiller = 8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(i32)]
#[serde(rename_all = "snake_case")]
pub enum RelationKind {
    Synonym = 1,
    Antonym = 2,
    RelatedTerm = 3,
    SeeAlso = 4,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(i32)]
#[serde(rename_all = "snake_case")]
pub enum SourceKind {
    CcCedict = 1,
    Proverbs = 2,
    Idioms = 3,
    Hsk = 5,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(i32)]
#[serde(rename_all = "snake_case")]
pub enum ReviewStatus {
    Pending = 1,
    Reviewed = 2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(i32)]
#[serde(try_from = "i32", into = "i32")]
pub enum Hsk2Band {
    One = 1,
    Two = 2,
    Three = 3,
    Four = 4,
    Five = 5,
    Six = 6,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(i32)]
#[serde(try_from = "i32", into = "i32")]
pub enum Hsk3Band {
    One = 1,
    Two = 2,
    Three = 3,
    Four = 4,
    Five = 5,
    Six = 6,
    SevenToNine = 7,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(i32)]
#[serde(rename_all = "snake_case")]
pub enum SourceLicenseStatus {
    Unverified = 1,
    Approved = 2,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceSnapshot {
    pub id: SourceSnapshotId,
    pub kind: SourceKind,
    pub filename: String,
    pub sha256: String,
    pub attribution: String,
    pub license: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub upstream_reference: Option<String>,
    pub record_count: u32,
    pub license_status: SourceLicenseStatus,
}

impl SourceSnapshot {
    pub fn input_relative_path(&self) -> PathBuf {
        if self.kind == SourceKind::Hsk && self.filename == "hsk-complete-a66fd30.json" {
            Path::new("hsk-complete").join(&self.filename)
        } else {
            PathBuf::from(&self.filename)
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceReference {
    pub snapshot_id: SourceSnapshotId,
    pub record_id: SourceRecordId,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub original_text: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceOmission {
    pub snapshot_id: SourceSnapshotId,
    pub record_id: SourceRecordId,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LexicalForm {
    pub kind: FormKind,
    pub simplified: String,
    pub traditional: String,
    pub pinyin: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sense_ids: Vec<SenseId>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sources: Vec<SourceReference>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hsk: Option<HskMembership>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HskMembership {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hsk2: Option<Hsk2Band>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hsk3: Option<Hsk3Band>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GrammarLink {
    pub pattern_id: GrammarPatternId,
    pub role: GrammarRole,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LexicalReference {
    pub entry_id: LexicalEntryId,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sense_id: Option<SenseId>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LexicalRelation {
    pub kind: RelationKind,
    pub target: LexicalReference,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UsageExample {
    pub chinese: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub english: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pinyin: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sources: Vec<SourceReference>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LexicalSense {
    pub id: SenseId,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub glosses: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub definition: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub definition_zh: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub parts_of_speech: Vec<GrammaticalClass>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub category_ids: Vec<CategoryId>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub qualifiers: Vec<UsageQualifier>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub regions: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub classifiers: Vec<LexicalReference>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub grammar: Vec<GrammarLink>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub relations: Vec<LexicalRelation>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sources: Vec<SourceReference>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usage_note: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LexicalEntry {
    pub id: LexicalEntryId,
    pub simplified: String,
    pub traditional: String,
    pub pinyin: String,
    pub kind: EntryKind,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expression_subtype: Option<ExpressionSubtype>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub forms: Vec<LexicalForm>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hsk: Option<HskMembership>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub senses: Vec<LexicalSense>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub literal_gloss: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub origin: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub story: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sources: Vec<SourceReference>,
    pub review_status: ReviewStatus,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub relations: Vec<LexicalRelation>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub frequency_rank: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CategoryDefinition {
    pub id: CategoryId,
    pub slug: String,
    pub label: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_id: Option<CategoryId>,
    pub description: String,
    pub retired: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Dictionary {
    pub schema_version: u32,
    pub taxonomy_version: u32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub categories: Vec<CategoryDefinition>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub entries: Vec<LexicalEntry>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub retired_entry_ids: Vec<LexicalEntryId>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub retired_sense_ids: Vec<SenseId>,
    pub grammar_catalogue_sha256: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub source_snapshots: Vec<SourceSnapshot>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub grammar_pattern_ids: Vec<GrammarPatternId>,
    pub category_catalogue_sha256: String,
    pub entry_id_high_water: u32,
    pub sense_id_high_water: u32,
    pub sentence_id_high_water: u32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub retired_sentence_ids: Vec<ExampleSentenceId>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub example_sentences: Vec<ExampleSentence>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub entry_example_sentences: Vec<EntryExampleSentence>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub omissions: Vec<SourceOmission>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub difficulty: Option<DifficultyDataset>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub visual: Option<VisualDataset>,
}

impl Dictionary {
    pub fn canonicalize(&mut self) {
        self.categories.sort_unstable_by_key(|category| category.id);
        self.entries.sort_unstable_by_key(|entry| entry.id);
        self.retired_entry_ids.sort_unstable();
        self.retired_sense_ids.sort_unstable();
        self.retired_sentence_ids.sort_unstable();
        self.example_sentences
            .sort_unstable_by_key(|sentence| sentence.id);
        self.entry_example_sentences.sort_unstable_by_key(|link| {
            (
                link.entry_id,
                link.display_order,
                link.sentence_id,
                link.sense_id,
            )
        });
        self.grammar_pattern_ids.sort_unstable();
        self.source_snapshots
            .sort_unstable_by_key(|snapshot| snapshot.id);
        self.omissions
            .sort_unstable_by_key(|omission| (omission.snapshot_id, omission.record_id));
        if let Some(difficulty) = &mut self.difficulty {
            difficulty.canonicalize();
        }
        if let Some(visual) = &mut self.visual {
            visual.canonicalize();
        }
    }

    pub(crate) fn is_canonical_order(&self) -> bool {
        self.categories.is_sorted_by_key(|category| category.id)
            && self.entries.is_sorted_by_key(|entry| entry.id)
            && self.retired_entry_ids.is_sorted()
            && self.retired_sense_ids.is_sorted()
            && self.retired_sentence_ids.is_sorted()
            && self
                .example_sentences
                .is_sorted_by_key(|sentence| sentence.id)
            && self.entry_example_sentences.is_sorted_by_key(|link| {
                (
                    link.entry_id,
                    link.display_order,
                    link.sentence_id,
                    link.sense_id,
                )
            })
            && self.grammar_pattern_ids.is_sorted()
            && self
                .source_snapshots
                .is_sorted_by_key(|snapshot| snapshot.id)
            && self
                .omissions
                .is_sorted_by_key(|omission| (omission.snapshot_id, omission.record_id))
            && self
                .difficulty
                .as_ref()
                .is_none_or(|difficulty| difficulty.is_canonical_order())
            && self.visual.as_ref().is_none_or(|visual| visual.is_canonical_order())
    }
}
