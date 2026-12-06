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
