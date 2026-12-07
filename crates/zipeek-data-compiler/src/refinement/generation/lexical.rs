use std::{collections::{BTreeSet, HashSet}, hash::Hash};

use serde_json::{Value, json};
use zipeek_data_protocol::{CategoryDefinition, EntryKind};

use crate::{error::{LexicalDraftError, Result}, lookup::SourceIndex};

use super::{evidence::Evidence, plan::Seed, schema::{self, Decision, LexicalDraft}};

const CATEGORY_LIMIT: usize = 24;

pub struct LexicalScope<'a> {
    categories: Vec<&'a CategoryDefinition>,
    grammar: BTreeSet<u32>,
    sources: BTreeSet<(u32, u32)>,
}

fn terms(text: &str) -> BTreeSet<String> {
    text.split(|character: char| !character.is_ascii_alphanumeric())
        .map(str::to_ascii_lowercase)
        .filter(|word| word.len() >= 3 && !matches!(word.as_str(),
            "the" | "and" | "for" | "with" | "from" | "that" | "this" | "not" | "used"
            | "use" | "one" | "also" | "include" | "includes" | "including" | "exclude"
            | "excludes" | "such" | "other" | "word" | "words" | "term" | "terms"))
        .collect()
}

fn category_candidates<'a>(
    categories: &'a [CategoryDefinition],
    source_glosses: &str,
    forms: &[&str],
    retrieved: &BTreeSet<u32>,
) -> Vec<&'a CategoryDefinition> {
    let query = terms(source_glosses);
    let mut ranked = categories.iter().filter(|category| !category.retired).filter_map(|category| {
        let label = terms(&format!("{} {}", category.label, category.slug));
        let include = category.description.split_once("Exclude:").map_or(category.description.as_str(), |(text, _)| text);
        let definition = terms(include);
        let exact_form = forms.iter().any(|form| !form.is_empty() && form.chars().any(|ch| !ch.is_ascii())
            && (category.label.contains(*form) || include.contains(*form)));
        let score = 12 * query.intersection(&label).count()
            + 2 * query.intersection(&definition).count()
            + if exact_form { 8 } else { 0 };
        let supplied_by_tool = retrieved.contains(&category.id.get());
        (supplied_by_tool || score > 0).then_some((supplied_by_tool, score, category))
    }).collect::<Vec<_>>();
    ranked.sort_unstable_by_key(|(tool, score, category)| (std::cmp::Reverse(*tool), std::cmp::Reverse(*score), category.id));
    ranked.into_iter().take(CATEGORY_LIMIT).map(|(_, _, category)| category).collect()
}

impl<'a> LexicalScope<'a> {
    pub fn new(index: &'a SourceIndex, seed: &Seed, evidence: &Evidence) -> Self {
        let glosses = seed.record.value["glosses"].as_array().into_iter().flatten()
            .filter_map(Value::as_str).collect::<Vec<_>>().join(" ");
        let forms: Vec<_> = std::iter::once((seed.simplified.as_str(), seed.traditional.as_str()))
            .chain(seed.forms.iter().map(|form| (form.simplified.as_str(), form.traditional.as_str())))
            .flat_map(|(a, b)| [a, b]).collect();
        let categories = category_candidates(&index.dictionary.categories, &glosses, &forms, evidence.category_ids());
        let grammar = index.dictionary.grammar_pattern_ids.iter().map(|id| id.get())
            .filter(|id| evidence.grammar_ids().contains(id)).collect();
        let sources = evidence.source_ids().iter().copied().filter(|(snapshot, ordinal)| {
            (2..=4).contains(snapshot) && index.record(*snapshot, *ordinal).is_some_and(|record| {
                record.forms.iter().any(|form| forms.contains(&form.as_str()))
            })
        }).collect();
        Self { categories, grammar, sources }
    }

    pub fn category_count(&self) -> usize {
        self.categories.len()
    }

    pub fn prompt_data(&self) -> Value {
        json!({
            "category_candidates": self.categories,
            "eligible_grammar_pattern_ids": self.grammar,
            "eligible_related_sources": self.sources.iter().map(|(snapshot_id, record_id)| json!({"snapshot_id": snapshot_id, "record_id": record_id})).collect::<Vec<_>>()
        })
    }

    pub fn schema(&self) -> Value {
        let categories = self.categories.iter().map(|category| category.id.get()).collect::<Vec<_>>();
        let grammar = self.grammar.iter().copied().collect::<Vec<_>>();
        let snapshots = self.sources.iter().map(|(snapshot, _)| *snapshot).collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>();
        let records = self.sources.iter().map(|(_, record)| *record).collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>();
        schema::lexical_scoped(&categories, &grammar, &snapshots, &records)
    }

    pub fn validate(&self, draft: &LexicalDraft) -> Result<()> {
        if draft.editorial_note.trim().is_empty() {
            return Err(LexicalDraftError::Shape("editorial_note must not be blank").into());
        }
        if draft.decision == Decision::Defer {
            if draft.kind.is_some() || draft.expression_subtype.is_some() || !draft.senses.is_empty() || !draft.related_sources.is_empty() {
                return Err(LexicalDraftError::Shape("defer requires null kind/subtype and empty senses/related_sources").into());
            }
            return Ok(());
        }
        let kind = draft.kind.ok_or(LexicalDraftError::Shape("propose requires kind"))?;
        if draft.senses.is_empty() {
            return Err(LexicalDraftError::Shape("propose requires at least one sense").into());
        }
        if draft.expression_subtype.is_some() && !matches!(kind, EntryKind::Idiom | EntryKind::Proverb | EntryKind::Saying | EntryKind::FixedPhrase) {
            return Err(LexicalDraftError::Shape("expression_subtype is only valid for idiom, proverb, saying or fixed_phrase").into());
        }
        let mut referenced = BTreeSet::new();
        for source in &draft.related_sources {
            let pair = (source.snapshot_id, source.record_id);
            if !self.sources.contains(&pair) || !referenced.insert(pair) {
                return Err(LexicalDraftError::Source { snapshot_id: pair.0, record_id: pair.1 }.into());
            }
        }
        for sense in &draft.senses {
            if sense.glosses.is_empty() {
                return Err(LexicalDraftError::Shape("every sense requires at least one gloss").into());
            }
            check_texts(&sense.glosses, "sense.glosses")?;
            check_texts(&sense.regions, "sense.regions")?;
            check_optional(&sense.definition, "sense.definition")?;
            check_optional(&sense.usage_note, "sense.usage_note")?;
            check_unique(&sense.parts_of_speech, "sense.parts_of_speech")?;
            check_unique(&sense.category_ids, "sense.category_ids")?;
            check_unique(&sense.qualifiers, "sense.qualifiers")?;
            for category in &sense.category_ids {
                if !self.categories.iter().any(|candidate| candidate.id == *category) {
                    return Err(LexicalDraftError::Category { id: category.get() }.into());
                }
            }
            let mut links = HashSet::new();
            for link in &sense.grammar {
                if !self.grammar.contains(&link.pattern_id.get()) {
                    return Err(LexicalDraftError::Grammar { id: link.pattern_id.get() }.into());
                }
                check_optional(&link.note, "grammar.note")?;
                if !links.insert((link.pattern_id, link.role)) {
                    return Err(LexicalDraftError::Field("sense.grammar").into());
                }
            }
        }
        Ok(())
    }
}

fn check_unique<T: Eq + Hash>(values: &[T], field: &'static str) -> Result<()> {
    let mut seen = HashSet::new();
    if values.iter().any(|value| !seen.insert(value)) {
        return Err(LexicalDraftError::Field(field).into());
    }
    Ok(())
}

fn check_texts(values: &[String], field: &'static str) -> Result<()> {
    if values.iter().any(|value| value.trim().is_empty()) {
        return Err(LexicalDraftError::Field(field).into());
    }
    check_unique(values, field)
}

fn check_optional(value: &Option<String>, field: &'static str) -> Result<()> {
    if value.as_deref().is_some_and(|value| value.trim().is_empty()) {
        return Err(LexicalDraftError::Field(field).into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::CompilerError;
    use zipeek_ai_tools::{validate_schema, validate_value};

    fn category(id: u32, label: &str, description: &str, retired: bool) -> CategoryDefinition {
        serde_json::from_value(json!({"id": id, "label": label, "slug": label, "description": description, "retired": retired})).unwrap()
    }

    fn draft(category_ids: Value) -> Value {
        json!({"decision":"propose", "kind":"term", "expression_subtype":null,
            "senses":[{"glosses":["emergency police number"],"definition":null,"parts_of_speech":["noun"],
                "category_ids":category_ids,"qualifiers":[],"regions":[],"grammar":[],"usage_note":null}],
            "related_sources":[],"editorial_note":"Pending review"})
    }

    #[test]
    fn record_one_can_use_compiler_taxonomy_without_tool_calls() {
        let categories = vec![category(1, "Emergency services", "Include: emergency police telephone numbers", false),
            category(2, "Retired emergency", "police emergency", true),
            category(3, "Food", "Include: meals. Exclude: emergency services", false)];
        let candidates = category_candidates(&categories, "emergency police telephone number", &["110"], &BTreeSet::new());
        assert_eq!(candidates.iter().map(|category| category.id.get()).collect::<Vec<_>>(), vec![1]);
        let scope = LexicalScope { categories: candidates, grammar: BTreeSet::new(), sources: BTreeSet::new() };
        let contract = scope.schema();
        validate_schema(&contract).unwrap();
        let valid = draft(json!([1]));
        validate_value(&contract, &valid).unwrap();
        scope.validate(&serde_json::from_value(valid).unwrap()).unwrap();
        let invalid = draft(json!([2]));
        assert!(validate_value(&contract, &invalid).is_err());
        assert!(matches!(scope.validate(&serde_json::from_value(invalid).unwrap()), Err(CompilerError::LexicalDraft(LexicalDraftError::Category { id: 2 }))));
    }

    #[test]
    fn pinned_taxonomy_contains_a_candidate_for_actual_first_cedict_record() {
        let metadata: Value = serde_json::from_str(include_str!("../../../data/metadata.json")).unwrap();
        let categories: Vec<CategoryDefinition> = serde_json::from_value(metadata["categories"].clone()).unwrap();
        let candidates = category_candidates(&categories,
            "the emergency number for law enforcement in Mainland China and Taiwan", &["110"], &BTreeSet::new());
        assert!(candidates.iter().any(|category| category.id.get() == 204));
        assert!(candidates.len() <= CATEGORY_LIMIT);
    }

    #[test]
    fn empty_scope_allows_unclassified_proposal_but_no_invented_links() {
        let scope = LexicalScope { categories: vec![], grammar: BTreeSet::new(), sources: BTreeSet::new() };
        let contract = scope.schema();
        validate_schema(&contract).unwrap();
        let mut value = draft(json!([]));
        validate_value(&contract, &value).unwrap();
        scope.validate(&serde_json::from_value(value.clone()).unwrap()).unwrap();
        value["senses"][0]["grammar"] = json!([{"pattern_id":0,"role":"slot_filler","note":null}]);
        assert!(validate_value(&contract, &value).is_err());
        assert!(matches!(scope.validate(&serde_json::from_value(value).unwrap()), Err(CompilerError::LexicalDraft(LexicalDraftError::Grammar { id: 0 }))));
    }

    #[test]
    fn retrieved_grammar_zero_and_exact_source_pair_remain_eligible() {
        let scope = LexicalScope { categories: vec![], grammar: BTreeSet::from([0]), sources: BTreeSet::from([(2, 7)]) };
        let mut value = draft(json!([]));
        value["senses"][0]["grammar"] = json!([{"pattern_id":0,"role":"slot_filler","note":null}]);
        value["related_sources"] = json!([{"snapshot_id":2,"record_id":7}]);
        validate_schema(&scope.schema()).unwrap();
        validate_value(&scope.schema(), &value).unwrap();
        scope.validate(&serde_json::from_value(value).unwrap()).unwrap();
    }

    #[test]
    fn lexical_semantics_reject_duplicate_glosses_and_mismatched_source_pairs() {
        let scope = LexicalScope { categories: vec![], grammar: BTreeSet::new(), sources: BTreeSet::from([(2, 7), (3, 9)]) };
        let mut value = draft(json!([]));
        value["senses"][0]["glosses"] = json!(["number", "number"]);
        assert!(matches!(scope.validate(&serde_json::from_value(value).unwrap()), Err(CompilerError::LexicalDraft(LexicalDraftError::Field("sense.glosses")))));
        let mut value = draft(json!([]));
        value["related_sources"] = json!([{"snapshot_id":2,"record_id":9}]);
        assert!(matches!(scope.validate(&serde_json::from_value(value).unwrap()), Err(CompilerError::LexicalDraft(LexicalDraftError::Source { snapshot_id: 2, record_id: 9 }))));
    }
}
