use super::super::{
    SourceSense, qualifiers::extract_qualifiers, relations::lexical_reference,
    sense_kind::classify,
};

pub(super) struct SenseDisplayRecord {
    pub word_id: i32,
    pub sense_order: i32,
    pub definition: Option<String>,
    pub derivation: &'static str,
    pub kind: &'static str,
}

pub(super) struct SenseQualifierRecord {
    pub word_id: i32,
    pub sense_order: i32,
    pub kind: &'static str,
    pub code: &'static str,
    pub annotation: String,
}

pub(super) struct SenseRelationRecord {
    pub word_id: i32,
    pub sense_order: i32,
    pub relation_type: &'static str,
    pub target_simplified: String,
    pub target_traditional: Option<String>,
    pub target_pinyin: Option<String>,
    pub source_annotation: String,
}

#[derive(Default)]
pub(super) struct DerivedSenses {
    pub displays: Vec<SenseDisplayRecord>,
    pub qualifiers: Vec<SenseQualifierRecord>,
    pub relations: Vec<SenseRelationRecord>,
}

impl DerivedSenses {
    pub fn from_senses(senses: &[SourceSense]) -> Self {
        let mut rows = Self {
            displays: Vec::with_capacity(senses.len()),
            ..Self::default()
        };
        for sense in senses {
            let reference = lexical_reference(&sense.gloss);
            let (definition, derivation): (Option<&str>, &'static str) = match reference.as_ref() {
                Some(value) if value.definition.is_empty() => (None, "relation_only"),
                Some(value) => (Some(value.definition.as_str()), "explicit_annotation_removed"),
                None => (Some(sense.gloss.as_str()), "source_verbatim"),
            };
            let (clean_definition, qualifiers) = definition
                .map(extract_qualifiers)
                .unwrap_or_else(|| (String::new(), Vec::new()));
            let derivation = if !qualifiers.is_empty() && derivation == "source_verbatim" {
                "explicit_annotation_removed"
            } else {
                derivation
            };
            let word_id = sense.word_id.as_i32();
            rows.displays.push(SenseDisplayRecord {
                word_id,
                sense_order: sense.sense_order,
                definition: definition.map(|_| clean_definition),
                derivation,
                kind: classify(&sense.gloss, derivation == "relation_only").as_str(),
            });
            rows.qualifiers.extend(qualifiers.into_iter().map(|qualifier| SenseQualifierRecord {
                word_id,
                sense_order: sense.sense_order,
                kind: qualifier.kind,
                code: qualifier.code,
                annotation: qualifier.annotation,
            }));
            if let Some(reference) = reference {
                rows.relations.push(SenseRelationRecord {
                    word_id,
                    sense_order: sense.sense_order,
                    relation_type: reference.relation_type,
                    target_simplified: reference.target_simplified,
                    target_traditional: reference.target_traditional,
                    target_pinyin: reference.target_pinyin,
                    source_annotation: reference.source_annotation,
                });
            }
        }
        rows
    }
}
