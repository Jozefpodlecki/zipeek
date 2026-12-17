#[derive(Clone, PartialEq, ::prost::Message)]
pub(super) struct SourceSnapshot {
    #[prost(uint32, tag = "1")]
    pub(super) id: u32,
    #[prost(int32, tag = "2")]
    pub(super) kind: i32,
    #[prost(string, tag = "3")]
    pub(super) filename: String,
    #[prost(string, tag = "4")]
    pub(super) sha256: String,
    #[prost(string, tag = "5")]
    pub(super) attribution: String,
    #[prost(string, tag = "6")]
    pub(super) license: String,
    #[prost(string, optional, tag = "7")]
    pub(super) upstream_reference: Option<String>,
    #[prost(uint32, tag = "8")]
    pub(super) record_count: u32,
    #[prost(int32, tag = "9")]
    pub(super) license_status: i32,
}

#[derive(Clone, PartialEq, ::prost::Message)]
pub(super) struct SourceReference {
    #[prost(uint32, tag = "1")]
    pub(super) snapshot_id: u32,
    #[prost(uint32, tag = "2")]
    pub(super) record_id: u32,
    #[prost(string, optional, tag = "3")]
    pub(super) original_text: Option<String>,
}

#[derive(Clone, PartialEq, ::prost::Message)]
pub(super) struct SourceOmission {
    #[prost(uint32, tag = "1")]
    pub(super) snapshot_id: u32,
    #[prost(uint32, tag = "2")]
    pub(super) record_id: u32,
    #[prost(string, tag = "3")]
    pub(super) reason: String,
}

#[derive(Clone, PartialEq, ::prost::Message)]
pub(super) struct LexicalForm {
    #[prost(int32, tag = "1")]
    pub(super) kind: i32,
    #[prost(string, tag = "2")]
    pub(super) simplified: String,
    #[prost(string, tag = "3")]
    pub(super) traditional: String,
    #[prost(string, tag = "4")]
    pub(super) pinyin: String,
    #[prost(uint32, repeated, tag = "5")]
    pub(super) sense_ids: Vec<u32>,
    #[prost(message, repeated, tag = "6")]
    pub(super) sources: Vec<SourceReference>,
    #[prost(message, optional, tag = "7")]
    pub(super) hsk: Option<HskMembership>,
}

#[derive(Clone, PartialEq, ::prost::Message)]
pub(super) struct HskMembership {
    #[prost(int32, optional, tag = "1")]
    pub(super) hsk2: Option<i32>,
    #[prost(int32, optional, tag = "2")]
    pub(super) hsk3: Option<i32>,
}

#[derive(Clone, PartialEq, ::prost::Message)]
pub(super) struct GrammarLink {
    #[prost(uint32, optional, tag = "1")]
    pub(super) pattern_id: Option<u32>,
    #[prost(int32, tag = "2")]
    pub(super) role: i32,
    #[prost(string, optional, tag = "3")]
    pub(super) note: Option<String>,
}

#[derive(Clone, PartialEq, ::prost::Message)]
pub(super) struct LexicalReference {
    #[prost(uint32, tag = "1")]
    pub(super) entry_id: u32,
    #[prost(uint32, optional, tag = "2")]
    pub(super) sense_id: Option<u32>,
}

#[derive(Clone, PartialEq, ::prost::Message)]
pub(super) struct LexicalRelation {
    #[prost(int32, tag = "1")]
    pub(super) kind: i32,
    #[prost(message, optional, tag = "2")]
    pub(super) target: Option<LexicalReference>,
}

#[derive(Clone, PartialEq, ::prost::Message)]
pub(super) struct UsageExample {
    #[prost(string, tag = "1")]
    pub(super) chinese: String,
    #[prost(string, optional, tag = "2")]
    pub(super) english: Option<String>,
    #[prost(string, optional, tag = "3")]
    pub(super) pinyin: Option<String>,
    #[prost(message, repeated, tag = "4")]
    pub(super) sources: Vec<SourceReference>,
}

#[derive(Clone, PartialEq, ::prost::Message)]
pub(super) struct LexicalSense {
    #[prost(uint32, tag = "1")]
    pub(super) id: u32,
    #[prost(string, repeated, tag = "2")]
    pub(super) glosses: Vec<String>,
    #[prost(string, optional, tag = "3")]
    pub(super) definition: Option<String>,
    #[prost(string, optional, tag = "4")]
    pub(super) definition_zh: Option<String>,
    #[prost(int32, repeated, tag = "5")]
    pub(super) parts_of_speech: Vec<i32>,
    #[prost(uint32, repeated, tag = "6")]
    pub(super) category_ids: Vec<u32>,
    #[prost(int32, repeated, tag = "7")]
    pub(super) qualifiers: Vec<i32>,
    #[prost(string, repeated, tag = "8")]
    pub(super) regions: Vec<String>,
    #[prost(message, repeated, tag = "9")]
    pub(super) classifiers: Vec<LexicalReference>,
    #[prost(message, repeated, tag = "10")]
    pub(super) grammar: Vec<GrammarLink>,
    #[prost(message, repeated, tag = "11")]
    pub(super) relations: Vec<LexicalRelation>,
    #[prost(message, repeated, tag = "13")]
    pub(super) sources: Vec<SourceReference>,
    #[prost(string, optional, tag = "14")]
    pub(super) usage_note: Option<String>,
}

#[derive(Clone, PartialEq, ::prost::Message)]
pub(super) struct LexicalEntry {
    #[prost(uint32, tag = "1")]
    pub(super) id: u32,
    #[prost(string, tag = "2")]
    pub(super) simplified: String,
    #[prost(string, tag = "3")]
    pub(super) traditional: String,
    #[prost(string, tag = "4")]
    pub(super) pinyin: String,
    #[prost(int32, tag = "5")]
    pub(super) kind: i32,
    #[prost(int32, optional, tag = "6")]
    pub(super) expression_subtype: Option<i32>,
    #[prost(message, repeated, tag = "7")]
    pub(super) forms: Vec<LexicalForm>,
    #[prost(message, optional, tag = "8")]
    pub(super) hsk: Option<HskMembership>,
    #[prost(message, repeated, tag = "9")]
    pub(super) senses: Vec<LexicalSense>,
    #[prost(string, optional, tag = "10")]
    pub(super) literal_gloss: Option<String>,
    #[prost(string, optional, tag = "11")]
    pub(super) origin: Option<String>,
    #[prost(string, optional, tag = "12")]
    pub(super) story: Option<String>,
    #[prost(message, repeated, tag = "13")]
    pub(super) sources: Vec<SourceReference>,
    #[prost(int32, tag = "14")]
    pub(super) review_status: i32,
    #[prost(message, repeated, tag = "15")]
    pub(super) relations: Vec<LexicalRelation>,
    #[prost(uint32, optional, tag = "16")]
    pub(super) frequency_rank: Option<u32>,
}

#[derive(Clone, PartialEq, ::prost::Message)]
pub(super) struct CategoryDefinition {
    #[prost(uint32, tag = "1")]
    pub(super) id: u32,
    #[prost(string, tag = "2")]
    pub(super) slug: String,
    #[prost(string, tag = "3")]
    pub(super) label: String,
    #[prost(uint32, optional, tag = "4")]
    pub(super) parent_id: Option<u32>,
    #[prost(string, tag = "5")]
    pub(super) description: String,
    #[prost(bool, tag = "6")]
    pub(super) retired: bool,
}

#[derive(Clone, PartialEq, ::prost::Message)]
pub(super) struct Dictionary {
    #[prost(uint32, tag = "1")]
    pub(super) schema_version: u32,
    #[prost(uint32, tag = "2")]
    pub(super) taxonomy_version: u32,
    #[prost(message, repeated, tag = "3")]
    pub(super) categories: Vec<CategoryDefinition>,
    #[prost(message, repeated, tag = "4")]
    pub(super) entries: Vec<LexicalEntry>,
    #[prost(uint32, repeated, tag = "5")]
    pub(super) retired_entry_ids: Vec<u32>,
    #[prost(uint32, repeated, tag = "6")]
    pub(super) retired_sense_ids: Vec<u32>,
    #[prost(string, tag = "7")]
    pub(super) grammar_catalogue_sha256: String,
    #[prost(message, repeated, tag = "8")]
    pub(super) source_snapshots: Vec<SourceSnapshot>,
    #[prost(uint32, repeated, tag = "9")]
    pub(super) grammar_pattern_ids: Vec<u32>,
    #[prost(string, tag = "10")]
    pub(super) category_catalogue_sha256: String,
    #[prost(uint32, tag = "11")]
    pub(super) entry_id_high_water: u32,
    #[prost(uint32, tag = "12")]
    pub(super) sense_id_high_water: u32,
    #[prost(message, repeated, tag = "13")]
    pub(super) omissions: Vec<SourceOmission>,
    #[prost(uint32, tag = "14")]
    pub(super) sentence_id_high_water: u32,
    #[prost(uint32, repeated, tag = "15")]
    pub(super) retired_sentence_ids: Vec<u32>,
    #[prost(message, repeated, tag = "16")]
    pub(super) example_sentences: Vec<ExampleSentence>,
    #[prost(message, repeated, tag = "17")]
    pub(super) entry_example_sentences: Vec<EntryExampleSentence>,
    #[prost(message, optional, tag = "18")]
    pub(super) difficulty: Option<DifficultyDataset>,
    #[prost(message, optional, tag = "19")]
    pub(super) visual: Option<VisualDataset>,
}

#[derive(Clone, PartialEq, ::prost::Message)]
pub(super) struct ModelProvenance {
    #[prost(string, tag = "1")]
    pub(super) provider: String,
    #[prost(string, tag = "2")]
    pub(super) model: String,
}

#[derive(Clone, PartialEq, ::prost::Message)]
pub(super) struct ExampleSentence {
    #[prost(uint32, tag = "1")]
    pub(super) id: u32,
    #[prost(message, optional, tag = "2")]
    pub(super) content: Option<UsageExample>,
    #[prost(string, optional, tag = "3")]
    pub(super) traditional: Option<String>,
    #[prost(int32, tag = "4")]
    pub(super) source_kind: i32,
    #[prost(message, optional, tag = "5")]
    pub(super) model_provenance: Option<ModelProvenance>,
    #[prost(int32, tag = "6")]
    pub(super) review_status: i32,
}

#[derive(Clone, PartialEq, ::prost::Message)]
pub(super) struct EntryExampleSentence {
    #[prost(uint32, tag = "1")]
    pub(super) entry_id: u32,
    #[prost(uint32, tag = "2")]
    pub(super) sentence_id: u32,
    #[prost(uint32, optional, tag = "3")]
    pub(super) sense_id: Option<u32>,
    #[prost(uint32, tag = "4")]
    pub(super) display_order: u32,
}

#[derive(Clone, PartialEq, ::prost::Message)]
pub(super) struct DifficultyFramework {
    #[prost(string, tag = "1")]
    pub(super) id: String,
    #[prost(uint32, tag = "2")]
    pub(super) version: u32,
    #[prost(string, tag = "3")]
    pub(super) reference_population: String,
    #[prost(string, tag = "4")]
    pub(super) status: String,
    #[prost(uint32, tag = "5")]
    pub(super) minimum: u32,
    #[prost(uint32, tag = "6")]
    pub(super) maximum: u32,
    #[prost(uint32, tag = "7")]
    pub(super) minimum_weight_coverage: u32,
    #[prost(string, tag = "8")]
    pub(super) aggregation: String,
    #[prost(string, tag = "9")]
    pub(super) rounding: String,
    #[prost(string, tag = "10")]
    pub(super) missing_policy: String,
    #[prost(string, tag = "11")]
    pub(super) weight_unit: String,
}

#[derive(Clone, PartialEq, ::prost::Message)]
pub(super) struct DifficultyLevel {
    #[prost(uint32, tag = "1")]
    pub(super) score: u32,
    #[prost(string, tag = "2")]
    pub(super) label: String,
    #[prost(string, tag = "3")]
    pub(super) description: String,
}

#[derive(Clone, PartialEq, ::prost::Message)]
pub(super) struct DifficultyRubric {
    #[prost(uint32, tag = "1")]
    pub(super) score: u32,
    #[prost(string, tag = "2")]
    pub(super) description: String,
}

#[derive(Clone, PartialEq, ::prost::Message)]
pub(super) struct DifficultyMetric {
    #[prost(string, tag = "1")]
    pub(super) id: String,
    #[prost(uint32, tag = "2")]
    pub(super) weight: u32,
    #[prost(int32, tag = "3")]
    pub(super) assessment_method: i32,
    #[prost(string, tag = "4")]
    pub(super) description: String,
    #[prost(message, repeated, tag = "5")]
    pub(super) rubric: Vec<DifficultyRubric>,
}

#[derive(Clone, PartialEq, ::prost::Message)]
pub(super) struct DifficultyMetrics {
    #[prost(int32, tag = "1")]
    pub(super) entity_type: i32,
    #[prost(message, repeated, tag = "2")]
    pub(super) metrics: Vec<DifficultyMetric>,
}

#[derive(Clone, PartialEq, ::prost::Message)]
pub(super) struct DifficultyValue {
    #[prost(string, tag = "1")]
    pub(super) metric_id: String,
    #[prost(uint32, optional, tag = "2")]
    pub(super) score: Option<u32>,
    #[prost(string, optional, tag = "3")]
    pub(super) rationale: Option<String>,
}

#[derive(Clone, PartialEq, ::prost::Message)]
pub(super) struct DifficultyExample {
    #[prost(int32, tag = "1")]
    pub(super) entity_type: i32,
    #[prost(string, tag = "2")]
    pub(super) display: String,
    #[prost(string, tag = "3")]
    pub(super) meaning: String,
    #[prost(message, repeated, tag = "4")]
    pub(super) values: Vec<DifficultyValue>,
    #[prost(string, tag = "5")]
    pub(super) rationale: String,
}

#[derive(Clone, PartialEq, ::prost::Message)]
pub(super) struct DifficultyCalibration {
    #[prost(string, tag = "1")]
    pub(super) status: String,
    #[prost(message, repeated, tag = "2")]
    pub(super) examples: Vec<DifficultyExample>,
}

#[derive(Clone, PartialEq, ::prost::Message)]
pub(super) struct VocabularyDifficultyTarget {
    #[prost(uint32, tag = "1")]
    pub(super) entry_id: u32,
    #[prost(uint32, optional, tag = "2")]
    pub(super) sense_id: Option<u32>,
}

#[derive(Clone, PartialEq, ::prost::Message)]
pub(super) struct DifficultyAssessment {
    #[prost(message, optional, tag = "1")]
    pub(super) target: Option<DifficultyTarget>,
    #[prost(string, tag = "2")]
    pub(super) framework_id: String,
    #[prost(uint32, tag = "3")]
    pub(super) version: u32,
    #[prost(message, repeated, tag = "4")]
    pub(super) values: Vec<DifficultyValue>,
    #[prost(int32, tag = "5")]
    pub(super) origin: i32,
    #[prost(message, optional, tag = "6")]
    pub(super) model_provenance: Option<ModelProvenance>,
    #[prost(string, optional, tag = "7")]
    pub(super) proposal_sha256: Option<String>,
    #[prost(string, tag = "8")]
    pub(super) editorial_note: String,
    #[prost(int32, tag = "9")]
    pub(super) review_status: i32,
    #[prost(string, optional, tag = "10")]
    pub(super) input_sha256: Option<String>,
}

#[derive(Clone, PartialEq, ::prost::Message)]
pub(super) struct DifficultyDataset {
    #[prost(message, optional, tag = "1")]
    pub(super) framework: Option<DifficultyFramework>,
    #[prost(message, repeated, tag = "2")]
    pub(super) levels: Vec<DifficultyLevel>,
    #[prost(message, repeated, tag = "3")]
    pub(super) definitions: Vec<DifficultyMetrics>,
    #[prost(message, optional, tag = "4")]
    pub(super) calibration: Option<DifficultyCalibration>,
    #[prost(message, repeated, tag = "5")]
    pub(super) assessments: Vec<DifficultyAssessment>,
}

#[derive(Clone, PartialEq, ::prost::Message)]
pub(super) struct SentenceDifficultyTarget {
    #[prost(string, tag = "1")]
    pub(super) sentence_id: String,
    #[prost(string, tag = "2")]
    pub(super) sentence_revision: String,
}

#[derive(Clone, PartialEq, ::prost::Message)]
pub(super) struct DifficultyTarget {
    #[prost(oneof = "difficulty_target::Entity", tags = "1, 2, 3, 4")]
    pub(super) entity: Option<difficulty_target::Entity>,
}

pub(super) mod difficulty_target {
    #[derive(Clone, PartialEq, ::prost::Oneof)]
    pub enum Entity {
        #[prost(string, tag = "1")]
        Hanzi(String),
        #[prost(message, tag = "2")]
        Vocabulary(super::VocabularyDifficultyTarget),
        #[prost(uint32, tag = "3")]
        GrammarPatternId(u32),
        #[prost(message, tag = "4")]
        Sentence(super::SentenceDifficultyTarget),
    }
}

#[derive(Clone, PartialEq, ::prost::Message)]
pub(super) struct VisualKindDefinition {
    #[prost(int32, tag = "1")]
    pub(super) kind: i32,
    #[prost(string, tag = "2")]
    pub(super) description: String,
}

#[derive(Clone, PartialEq, ::prost::Message)]
pub(super) struct VisualMethodology {
    #[prost(string, tag = "1")]
    pub(super) methodology_id: String,
    #[prost(uint32, tag = "2")]
    pub(super) version: u32,
    #[prost(string, tag = "3")]
    pub(super) description: String,
    #[prost(message, repeated, tag = "4")]
    pub(super) classifications: Vec<VisualKindDefinition>,
    #[prost(uint32, tag = "5")]
    pub(super) max_subject_chars: u32,
    #[prost(uint32, tag = "6")]
    pub(super) max_rationale_chars: u32,
    #[prost(string, tag = "7")]
    pub(super) fingerprint_contract: String,
    #[prost(string, tag = "8")]
    pub(super) definition_sha256: String,
    #[prost(uint32, tag = "9")]
    pub(super) max_family_memberships: u32,
    #[prost(uint32, tag = "10")]
    pub(super) max_representations: u32,
}

#[derive(Clone, PartialEq, ::prost::Message)]
pub(super) struct VisualProvenance {
    #[prost(int32, tag = "1")]
    pub(super) origin: i32,
    #[prost(message, optional, tag = "2")]
    pub(super) model_provenance: Option<ModelProvenance>,
    #[prost(string, optional, tag = "3")]
    pub(super) proposal_sha256: Option<String>,
}

#[derive(Clone, PartialEq, ::prost::Message)]
pub(super) struct VisualFamily {
    #[prost(string, tag = "1")]
    pub(super) family_id: String,
    #[prost(string, tag = "2")]
    pub(super) label: String,
    #[prost(string, tag = "3")]
    pub(super) definition: String,
    #[prost(string, repeated, tag = "4")]
    pub(super) aliases: Vec<String>,
    #[prost(message, optional, tag = "5")]
    pub(super) provenance: Option<VisualProvenance>,
    #[prost(int32, tag = "6")]
    pub(super) review_status: i32,
}

#[derive(Clone, PartialEq, ::prost::Message)]
pub(super) struct VisualRepresentation {
    #[prost(string, tag = "1")]
    pub(super) representation_id: String,
    #[prost(int32, tag = "2")]
    pub(super) representation_kind: i32,
    #[prost(string, tag = "3")]
    pub(super) visual_subject: String,
    #[prost(string, repeated, tag = "4")]
    pub(super) family_ids: Vec<String>,
    #[prost(message, optional, tag = "5")]
    pub(super) provenance: Option<VisualProvenance>,
    #[prost(int32, tag = "6")]
    pub(super) review_status: i32,
}

#[derive(Clone, PartialEq, ::prost::Message)]
pub(super) struct VisualAssessmentRepresentation {
    #[prost(string, tag = "1")]
    pub(super) representation_id: String,
    #[prost(int32, tag = "2")]
    pub(super) interpretation: i32,
    #[prost(string, tag = "3")]
    pub(super) rationale: String,
    #[prost(uint32, tag = "4")]
    pub(super) rank: u32,
    #[prost(int32, tag = "5")]
    pub(super) review_status: i32,
}

#[derive(Clone, PartialEq, ::prost::Message)]
pub(super) struct VisualAssessment {
    #[prost(string, tag = "1")]
    pub(super) methodology_id: String,
    #[prost(uint32, tag = "2")]
    pub(super) version: u32,
    #[prost(uint32, tag = "3")]
    pub(super) entry_id: u32,
    #[prost(uint32, tag = "4")]
    pub(super) sense_id: u32,
    #[prost(int32, tag = "5")]
    pub(super) outcome: i32,
    #[prost(string, tag = "6")]
    pub(super) rationale: String,
    #[prost(message, repeated, tag = "7")]
    pub(super) representations: Vec<VisualAssessmentRepresentation>,
    #[prost(message, optional, tag = "8")]
    pub(super) provenance: Option<VisualProvenance>,
    #[prost(string, tag = "9")]
    pub(super) input_sha256: String,
    #[prost(int32, tag = "10")]
    pub(super) review_status: i32,
}

#[derive(Clone, PartialEq, ::prost::Message)]
pub(super) struct VisualDataset {
    #[prost(message, optional, tag = "1")]
    pub(super) methodology: Option<VisualMethodology>,
    #[prost(message, repeated, tag = "2")]
    pub(super) families: Vec<VisualFamily>,
    #[prost(message, repeated, tag = "3")]
    pub(super) representations: Vec<VisualRepresentation>,
    #[prost(message, repeated, tag = "4")]
    pub(super) assessments: Vec<VisualAssessment>,
}
