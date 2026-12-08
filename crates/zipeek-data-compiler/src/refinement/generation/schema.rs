use std::collections::BTreeMap;

use serde::Deserialize;
use serde_json::{Map, Value, json};
use zipeek_data_protocol::difficulty::DifficultyMetric;
use zipeek_data_protocol::{
    CategoryId, EntryKind, ExpressionSubtype, GrammarLink, GrammaticalClass, UsageQualifier,
};

#[derive(Debug, serde::Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Decision {
    Propose,
    Defer,
}

#[derive(Debug, serde::Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceClaim {
    pub snapshot_id: u32,
    pub record_id: u32,
}

#[derive(Clone, Debug, serde::Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SenseDraft {
    pub glosses: Vec<String>,
    pub definition: Option<String>,
    pub parts_of_speech: Vec<GrammaticalClass>,
    pub category_ids: Vec<CategoryId>,
    pub qualifiers: Vec<UsageQualifier>,
    pub regions: Vec<String>,
    pub grammar: Vec<GrammarLink>,
    pub usage_note: Option<String>,
}

#[derive(Debug, serde::Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LexicalDraft {
    pub decision: Decision,
    pub kind: Option<EntryKind>,
    pub expression_subtype: Option<ExpressionSubtype>,
    pub senses: Vec<SenseDraft>,
    pub related_sources: Vec<SourceClaim>,
    pub editorial_note: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LexicalResponse {
    pub proposals: Vec<LexicalProposalDraft>,
    pub editorial_note: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LexicalProposalDraft {
    pub classification: String,
    pub senses: Vec<SenseDraft>,
    pub related_source_indices: Vec<usize>,
}

const KIND_NAMES: &[&str] = &[
    "word",
    "term",
    "idiom",
    "proverb",
    "saying",
    "fixed_phrase",
    "named_entity",
    "interjection_expression",
    "symbol",
    "morpheme",
];
const EXPRESSION_KINDS: &[&str] = &["idiom", "proverb", "saying", "fixed_phrase"];
const EXPRESSION_SUBTYPES: &[&str] = &["chengyu", "yanyu", "xiehouyu", "guanyongyu", "suyu"];

fn classification_names() -> Vec<String> {
    let mut names = KIND_NAMES
        .iter()
        .map(|kind| (*kind).to_owned())
        .collect::<Vec<_>>();
    for kind in EXPRESSION_KINDS {
        names.extend(
            EXPRESSION_SUBTYPES
                .iter()
                .map(|subtype| format!("{kind}:{subtype}")),
        );
    }
    names
}

pub fn classification_parts(
    classification: &str,
) -> Option<(EntryKind, Option<ExpressionSubtype>)> {
    let (kind, subtype) = match classification.split_once(':') {
        Some((kind, subtype)) => {
            if !EXPRESSION_KINDS.contains(&kind) || !EXPRESSION_SUBTYPES.contains(&subtype) {
                return None;
            }
            (kind, Some(serde_json::from_value(json!(subtype)).ok()?))
        }
        None => (classification, None),
    };
    let kind = serde_json::from_value(json!(kind)).ok()?;
    Some((kind, subtype))
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExampleDraft {
    pub sense_index: usize,
    pub chinese: String,
    pub traditional: String,
    pub pinyin: String,
    pub english: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExamplesDraft {
    pub examples: Vec<ExampleDraft>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MetricDraft {
    pub score: Option<u8>,
    pub rationale: String,
}

pub type MetricDrafts = BTreeMap<String, MetricDraft>;

fn object(properties: Value) -> Value {
    let required = properties
        .as_object()
        .map(|fields| fields.keys().cloned().collect::<Vec<_>>())
        .unwrap_or_default();
    json!({"type":"object", "properties":properties, "required":required, "additionalProperties":false})
}

fn text(max: usize) -> Value {
    json!({"type":"string", "minLength":1, "maxLength":max})
}

fn nullable_text(max: usize) -> Value {
    json!({"type":["string","null"], "minLength":1, "maxLength":max})
}

fn array(items: Value, min: usize, max: usize) -> Value {
    json!({"type":"array", "items":items, "minItems":min, "maxItems":max})
}

fn integer(min: u32, max: u32) -> Value {
    json!({"type":"integer", "minimum":min, "maximum":max})
}

fn choices(values: &[&str]) -> Value {
    json!({"type":"string", "enum":values})
}

fn nullable_choices(values: &[&str]) -> Value {
    let mut values: Vec<Value> = values.iter().map(|value| json!(value)).collect();
    values.push(Value::Null);
    json!({"type":["string","null"], "enum":values})
}

pub fn lexical() -> Value {
    let sense = object(json!({
        "glosses":array(text(240),1,5),
        "definition":nullable_text(500),
        "parts_of_speech":array(choices(&[
            "noun","proper_noun","verb","adjective","adverb","pronoun","numeral","classifier",
            "preposition","conjunction","particle","auxiliary","interjection","onomatopoeia","localizer","time_word"
        ]),0,4),
        "category_ids":array(integer(1,u32::MAX),0,4),
        "qualifiers":array(choices(&[
            "literal","figurative","literary","formal","colloquial","slang","internet_slang","vulgar","humorous",
            "euphemistic","derogatory","archaic","obsolete","historical","honorific","humble","polite","dialectal",
            "loanword","transliteration","bound_form","prefix","suffix"
        ]),0,5),
        "regions":array(text(80),0,3),
        "grammar":array(object(json!({
            "pattern_id":integer(0,u32::MAX),
            "role":choices(&["predicate","preposition","aspect_marker","particle","auxiliary","conjunction","fixed_component","slot_filler"]),
            "note":nullable_text(240)
        })),0,3),
        "usage_note":nullable_text(500)
    }));
    object(json!({
        "decision":choices(&["propose","defer"]),
        "kind":nullable_choices(KIND_NAMES),
        "expression_subtype":nullable_choices(EXPRESSION_SUBTYPES),
        "senses":array(sense,0,6),
        "related_sources":array(object(json!({"snapshot_id":integer(2,4),"record_id":integer(1,u32::MAX)})),0,8),
        "editorial_note":text(1000)
    }))
}

pub fn lexical_scoped(
    categories: &[u32],
    grammar: &[u32],
    snapshots: &[u32],
    records: &[u32],
) -> Value {
    let mut schema = lexical();
    let sense = &mut schema["properties"]["senses"]["items"]["properties"];
    if categories.is_empty() {
        sense["category_ids"]["maxItems"] = json!(0);
    } else {
        sense["category_ids"]["items"]["enum"] = json!(categories);
    }
    if grammar.is_empty() {
        sense["grammar"]["maxItems"] = json!(0);
    } else {
        sense["grammar"]["items"]["properties"]["pattern_id"]["enum"] = json!(grammar);
    }
    let related = &mut schema["properties"]["related_sources"];
    if snapshots.is_empty() || records.is_empty() {
        related["maxItems"] = json!(0);
    } else {
        related["items"]["properties"]["snapshot_id"]["enum"] = json!(snapshots);
        related["items"]["properties"]["record_id"]["enum"] = json!(records);
    }
    schema
}

pub fn lexical_response(categories: &[u32], grammar: &[u32], source_count: usize) -> Value {
    let checkpoint = lexical_scoped(categories, grammar, &[], &[]);
    let mut senses = checkpoint["properties"]["senses"].clone();
    senses["minItems"] = json!(1);
    let mut related = array(integer(1, u32::MAX), 0, 8);
    if source_count == 0 {
        related["maxItems"] = json!(0);
    } else {
        related["items"]["enum"] = json!((1..=source_count).collect::<Vec<_>>());
    }
    object(json!({
        "proposals":array(object(json!({
            "classification":{"type":"string","enum":classification_names(),
                "description":"Choose one entry kind, or an expression kind:subtype when supported by the evidence."},
            "senses":senses,
            "related_source_indices":related
        })),0,1),
        "editorial_note":text(1000)
    }))
}

pub fn examples() -> Value {
    object(json!({
        "examples":array(object(json!({
            "sense_index":integer(0,5),
            "chinese":text(160),
            "traditional":text(160),
            "pinyin":text(600),
            "english":text(320)
        })),0,3)
    }))
}

pub fn metrics(metrics: &[&DifficultyMetric]) -> Value {
    let properties: Map<String, Value> = metrics
        .iter()
        .map(|metric| {
            (
                metric.id.clone(),
                object(json!({
                    "score":{"type":["integer","null"],"minimum":1,"maximum":10},
                    "rationale":text(400)
                })),
            )
        })
        .collect();
    object(Value::Object(properties))
}

#[cfg(test)]
mod tests {
    use super::*;
    use zipeek_ai_tools::{validate_schema, validate_value};

    #[test]
    fn classification_enum_only_encodes_valid_kind_subtype_pairs() {
        let names = classification_names();
        assert_eq!(names.len(), 30);
        for name in names {
            let (kind, subtype) = classification_parts(&name).unwrap();
            assert!(
                subtype.is_none()
                    || matches!(
                        kind,
                        EntryKind::Idiom
                            | EntryKind::Proverb
                            | EntryKind::Saying
                            | EntryKind::FixedPhrase
                    )
            );
        }
        assert_eq!(classification_parts("word"), Some((EntryKind::Word, None)));
        assert_eq!(
            classification_parts("idiom:chengyu"),
            Some((EntryKind::Idiom, Some(ExpressionSubtype::Chengyu)))
        );
        assert!(classification_parts("word:chengyu").is_none());
        assert!(classification_parts("idiom:unknown").is_none());
    }

    #[test]
    fn lexical_response_encodes_deferral_without_inapplicable_fields() {
        let schema = lexical_response(&[], &[], 0);
        validate_schema(&schema).unwrap();
        let mut deferred = json!({"proposals":[],"editorial_note":"Needs review"});
        validate_value(&schema, &deferred).unwrap();
        deferred["decision"] = json!("defer");
        assert!(validate_value(&schema, &deferred).is_err());
        let empty = json!({"proposals":[{"classification":"word","senses":[],"related_source_indices":[]}],"editorial_note":"Review"});
        assert!(validate_value(&schema, &empty).is_err());
    }

    #[test]
    fn lexical_contract_disallows_model_allocated_fields() {
        let schema = lexical();
        validate_schema(&schema).unwrap();
        let mut draft = json!({"decision":"defer","kind":null,"expression_subtype":null,"senses":[],"related_sources":[],"editorial_note":"Needs variant review"});
        validate_value(&schema, &draft).unwrap();
        draft["id"] = json!(123);
        assert!(validate_value(&schema, &draft).is_err());
    }
}
