use std::{
    collections::{BTreeMap, BTreeSet, HashSet},
    hash::Hash,
};

use serde_json::{Value, json};
use zipeek_data_protocol::{CategoryDefinition, EntryKind};

use crate::{
    error::{LexicalDraftError, Result},
    lookup::SourceIndex,
};

use super::{
    evidence::Evidence,
    plan::Seed,
    schema::{self, Decision, LexicalDraft, LexicalResponse, SourceClaim},
};

const CATEGORY_LIMIT: usize = 24;

pub struct LexicalScope<'a> {
    categories: Vec<&'a CategoryDefinition>,
    grammar: BTreeSet<u32>,
    sources: BTreeSet<(u32, u32)>,
    domain_hints: Vec<DomainHint>,
}

#[derive(Debug, Clone, Copy)]
struct DomainHint {
    marker: &'static str,
    slug: &'static str,
}

const DOMAIN_HINTS: &[DomainHint] = &[
    DomainHint {
        marker: "(bird species of China)",
        slug: "birds",
    },
    DomainHint {
        marker: "(chemistry)",
        slug: "chemistry",
    },
];

fn has_domain_marker(gloss: &str, marker: &str) -> bool {
    let gloss = gloss.trim();
    gloss.starts_with(marker) || gloss.ends_with(marker)
}

fn domain_hints(glosses: &[&str]) -> Vec<DomainHint> {
    DOMAIN_HINTS
        .iter()
        .copied()
        .filter(|hint| {
            glosses
                .iter()
                .any(|gloss| has_domain_marker(gloss, hint.marker))
        })
        .collect()
}

fn strip_domain_marker(gloss: &str, marker: &str) -> Option<String> {
    let gloss = gloss.trim();
    let remaining = gloss
        .strip_prefix(marker)
        .or_else(|| gloss.strip_suffix(marker))?
        .trim();
    (!remaining.is_empty()).then(|| remaining.to_owned())
}

fn domain_category<'a>(
    categories: &[&'a CategoryDefinition],
    hint: DomainHint,
) -> Option<&'a CategoryDefinition> {
    categories
        .iter()
        .copied()
        .find(|category| category.slug == hint.slug && !category.retired)
}

fn category_in_domain(
    category: &CategoryDefinition,
    root: &CategoryDefinition,
    categories: &[&CategoryDefinition],
) -> bool {
    let mut current = category;
    for _ in 0..categories.len() {
        if current.id == root.id {
            return true;
        }
        let Some(parent) = current.parent_id else {
            return false;
        };
        let Some(next) = categories
            .iter()
            .copied()
            .find(|candidate| candidate.id == parent)
        else {
            return false;
        };
        current = next;
    }
    false
}

fn terms(text: &str) -> BTreeSet<String> {
    text.split(|character: char| !character.is_ascii_alphanumeric())
        .map(str::to_ascii_lowercase)
        .filter(|word| {
            word.len() >= 3
                && !matches!(
                    word.as_str(),
                    "the"
                        | "and"
                        | "for"
                        | "with"
                        | "from"
                        | "that"
                        | "this"
                        | "not"
                        | "used"
                        | "use"
                        | "one"
                        | "also"
                        | "include"
                        | "includes"
                        | "including"
                        | "exclude"
                        | "excludes"
                        | "such"
                        | "other"
                        | "word"
                        | "words"
                        | "term"
                        | "terms"
                )
        })
        .collect()
}

// Retrieval hints only: these never assign a category or override the editorial
// inclusion/exclusion contract. Ambiguous terms may suggest several candidates.
const CATEGORY_ALIASES: &[(&str, &str)] = &[
    (
        "animals",
        "animal species|wild animal|zoological|fauna|fish|bird|mammal|reptile|amphibian|insect",
    ),
    (
        "animal_breeds",
        "terrier|poodle|retriever|spaniel|dachshund|chihuahua|bulldog|sheepdog|greyhound|mastiff|schnauzer|beagle|husky|collie|dog breed|cat breed|horse breed|domesticated breed",
    ),
    (
        "mammals",
        "dog|canine|cat|feline|rodent|primate|marsupial|bat|elephant|dolphin|whale|ungulate|monkey|ape|deer|rabbit|squirrel|hedgehog|pangolin|terrier",
    ),
    (
        "birds",
        "bird species|avian|sparrowhawk|gadwall|sparrow|hawk|eagle|owl|falcon|warbler|finch|thrush|heron|egret|kingfisher|woodpecker|swallow|pigeon|dove|crane|pheasant|duck|goose|gull|tern|parrot|penguin|passerine",
    ),
    (
        "freshwater_animals",
        "freshwater fish|freshwater animal|barbel|carp|crucian carp|goldfish|loach|minnow|gudgeon|roach fish|tench|pike|trout|river fish|freshwater snail",
    ),
    (
        "marine_animals",
        "marine fish|sea fish|saltwater fish|shark|ray fish|seahorse|jellyfish|sea cucumber|sea urchin|starfish|coral animal|marine species",
    ),
    (
        "insects",
        "insect species|beetle|butterfly|moth|mosquito|dragonfly|damselfly|grasshopper|locust|cricket|cicada|aphid|weevil|termite|wasp|bee|ant|firefly",
    ),
    (
        "reptiles_amphibians",
        "reptile|amphibian|snake|lizard|gecko|tortoise|turtle|crocodile|alligator|salamander|newt|toad|frog",
    ),
    ("arachnids", "spider|scorpion|tarantula|arachnid|mite|tick"),
    (
        "crustaceans",
        "crustacean|crab|shrimp|prawn|lobster|crayfish|barnacle|krill",
    ),
    (
        "molluscs",
        "mollusc|mollusk|snail|slug|bivalve|clam|oyster|mussel|octopus|squid|cuttlefish|cephalopod|gastropod",
    ),
    (
        "plants",
        "plant species|botanical species|flora|flowering plant|shrub|tree species|herbaceous plant|fern|moss|orchid|conifer",
    ),
    (
        "medicine",
        "medicine|medical|clinical|healthcare|medical assistance",
    ),
    (
        "diseases",
        "syndrome|trisomy|disorder|disease|illness|pathological condition|congenital condition|infection|carcinoma|neoplasm",
    ),
    (
        "genetics",
        "chromosome|chromosomal|allele|genome|genotype|heredity|genetic mutation|trisomy",
    ),
    (
        "emergency_services",
        "emergency number|emergency telephone number|emergency hotline|medical emergency number|emergency dispatch|ambulance service",
    ),
    (
        "chemistry",
        "chemistry|chemical compound|chemical reaction|chemical substance|chemical element",
    ),
    (
        "chemical_elements",
        "osmium|ruthenium|rhodium|iridium|palladium|platinum|tungsten|molybdenum|lanthanide|actinide|ytterbium|terbium|gadolinium|neodymium|praseodymium|dysprosium|holmium|erbium|thulium|lutetium|scandium|yttrium|hafnium|tantalum|niobium|rhenium|technetium|promethium|europium|samarium|cerium|lanthanum|polonium|astatine|radon|francium|radium|actinium|thorium|uranium|neptunium|plutonium|americium|curium|berkelium|californium|einsteinium|fermium|mendelevium|nobelium|lawrencium|chemical element|periodic table",
    ),
    (
        "physics",
        "physics|physical phenomenon|quantum mechanics|electromagnetism|thermodynamics",
    ),
    (
        "mathematics",
        "math|mathematics|mathematical|calculus|equation|theorem",
    ),
    (
        "computing",
        "computing|computer science|software|algorithm|programming language|data structure",
    ),
    (
        "linguistics",
        "linguistics|linguistic|phonology|morphology|phoneme|allophone|syntactic analysis",
    ),
    ("law", "law|legal term|jurisprudence|statute|litigation"),
    (
        "astronomy",
        "astronomy|astronomical|celestial body|constellation|asteroid|nebula|quasar",
    ),
    (
        "geology",
        "geology|geological|sedimentary rock|igneous rock|metamorphic rock",
    ),
    ("buddhism", "buddhism|buddhist|bodhisattva|sutra|nirvana"),
    (
        "music",
        "music|musical instrument|musical composition|musical notation",
    ),
    ("sports", "sport|athletic competition|sports equipment"),
];

fn query_words(text: &str) -> Vec<String> {
    text.split(|character: char| !character.is_ascii_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_ascii_lowercase)
        .collect()
}

fn word_matches(query: &str, alias: &str) -> bool {
    query == alias
        || (alias.len() >= 3
            && query
                .strip_prefix(alias)
                .is_some_and(|suffix| matches!(suffix, "s" | "es")))
        || (alias.len() >= 4
            && alias.ends_with('y')
            && query.strip_suffix("ies") == alias.strip_suffix('y'))
}

fn phrase_matches(query: &[String], alias: &str) -> bool {
    let words = alias.split_ascii_whitespace().collect::<Vec<_>>();
    !words.is_empty()
        && query.windows(words.len()).any(|window| {
            window
                .iter()
                .zip(&words)
                .all(|(query, alias)| word_matches(query, alias))
        })
}

fn alias_categories(glosses: &[&str]) -> BTreeSet<&'static str> {
    let queries = glosses
        .iter()
        .map(|gloss| query_words(gloss))
        .collect::<Vec<_>>();
    CATEGORY_ALIASES
        .iter()
        .filter_map(|&(slug, aliases)| {
            aliases
                .split('|')
                .any(|alias| queries.iter().any(|query| phrase_matches(query, alias)))
                .then_some(slug)
        })
        .collect()
}

fn category_candidates<'a>(
    categories: &'a [CategoryDefinition],
    source_glosses: &[&str],
    forms: &[&str],
    retrieved: &BTreeSet<u32>,
    hints: &[DomainHint],
) -> Vec<&'a CategoryDefinition> {
    let query = source_glosses
        .iter()
        .flat_map(|gloss| terms(gloss))
        .collect::<BTreeSet<_>>();
    let aliases = alias_categories(source_glosses);
    let active = categories
        .iter()
        .filter(|category| !category.retired)
        .collect::<Vec<_>>();
    let roots = hints
        .iter()
        .filter_map(|hint| domain_category(&active, *hint))
        .collect::<Vec<_>>();
    let by_id = active
        .iter()
        .map(|category| (category.id.get(), *category))
        .collect::<BTreeMap<_, _>>();
    let mut ancestors = BTreeSet::new();
    for category in active.iter().copied().filter(|category| {
        aliases.contains(category.slug.as_str())
            || roots.iter().any(|root| root.id == category.id)
            || retrieved.contains(&category.id.get())
    }) {
        let mut parent = category.parent_id;
        for _ in 0..active.len() {
            let Some(id) = parent else {
                break;
            };
            let Some(next) = by_id.get(&id.get()) else {
                break;
            };
            if !ancestors.insert(id.get()) {
                break;
            }
            parent = next.parent_id;
        }
    }
    let mut ranked = categories
        .iter()
        .filter(|category| !category.retired)
        .filter_map(|category| {
            let label = terms(&format!("{} {}", category.label, category.slug));
            let include = category
                .description
                .split_once("Exclude:")
                .map_or(category.description.as_str(), |(text, _)| text);
            let definition = terms(include);
            let exact_form = forms.iter().any(|form| {
                !form.is_empty()
                    && form.chars().any(|ch| !ch.is_ascii())
                    && (category.label.contains(*form) || include.contains(*form))
            });
            let score = 12 * query.intersection(&label).count()
                + 2 * query.intersection(&definition).count()
                + if exact_form { 8 } else { 0 };
            let supplied_by_tool = retrieved.contains(&category.id.get());
            let explicit_domain = roots
                .iter()
                .any(|root| category_in_domain(category, root, &active));
            let direct_alias = aliases.contains(category.slug.as_str());
            let ancestor = ancestors.contains(&category.id.get());
            let domain_root = roots.iter().any(|root| root.id == category.id);
            let priority = if domain_root || direct_alias {
                3
            } else if ancestor || supplied_by_tool {
                2
            } else if explicit_domain {
                1
            } else {
                0
            };
            (priority > 0 || score > 0).then_some((priority, score, category))
        })
        .collect::<Vec<_>>();
    ranked.sort_unstable_by_key(|(priority, score, category)| {
        (
            std::cmp::Reverse(*priority),
            std::cmp::Reverse(*score),
            category.id,
        )
    });
    ranked
        .into_iter()
        .take(CATEGORY_LIMIT)
        .map(|(_, _, category)| category)
        .collect()
}

impl<'a> LexicalScope<'a> {
    pub fn new(index: &'a SourceIndex, seed: &Seed, evidence: &Evidence) -> Self {
        let source_glosses = seed.record.meaning_glosses().collect::<Vec<_>>();
        let domain_hints = domain_hints(&source_glosses);
        let forms: Vec<_> = std::iter::once((seed.simplified.as_str(), seed.traditional.as_str()))
            .chain(
                seed.forms
                    .iter()
                    .map(|form| (form.simplified.as_str(), form.traditional.as_str())),
            )
            .flat_map(|(a, b)| [a, b])
            .collect();
        let categories = category_candidates(
            &index.dictionary.categories,
            &source_glosses,
            &forms,
            evidence.category_ids(),
            &domain_hints,
        );
        tracing::debug!(source_glosses = ?source_glosses,
            candidate_ids = ?categories.iter().map(|category| category.id.get()).collect::<Vec<_>>(),
            "Category retrieval query and ranked candidates");
        let grammar = index
            .dictionary
            .grammar_pattern_ids
            .iter()
            .map(|id| id.get())
            .filter(|id| evidence.grammar_ids().contains(id))
            .collect();
        let sources = evidence
            .source_ids()
            .iter()
            .copied()
            .filter(|(snapshot, ordinal)| {
                (2..=4).contains(snapshot)
                    && index.record(*snapshot, *ordinal).is_some_and(|record| {
                        record
                            .forms
                            .iter()
                            .any(|form| forms.contains(&form.as_str()))
                    })
            })
            .collect();
        Self {
            categories,
            grammar,
            sources,
            domain_hints,
        }
    }

    pub fn category_count(&self) -> usize {
        self.categories.len()
    }

    pub fn prompt_data(&self) -> Value {
        json!({
            "category_candidates": self.categories,
            "explicit_domain_annotations": self.domain_hints.iter().map(|hint| json!({"marker":hint.marker,"category_slug":hint.slug})).collect::<Vec<_>>(),
            "eligible_grammar_pattern_ids": self.grammar,
            "eligible_related_sources": self.sources.iter().enumerate().map(|(index, (snapshot_id, record_id))| {
                json!({"selector": index + 1, "snapshot_id": snapshot_id, "record_id": record_id})
            }).collect::<Vec<_>>()
        })
    }

    pub fn schema(&self) -> Value {
        let categories = self
            .categories
            .iter()
            .map(|category| category.id.get())
            .collect::<Vec<_>>();
        let grammar = self.grammar.iter().copied().collect::<Vec<_>>();
        let snapshots = self
            .sources
            .iter()
            .map(|(snapshot, _)| *snapshot)
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        let records = self
            .sources
            .iter()
            .map(|(_, record)| *record)
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        schema::lexical_scoped(&categories, &grammar, &snapshots, &records)
    }

    pub fn response_schema(&self) -> Value {
        let categories = self
            .categories
            .iter()
            .map(|category| category.id.get())
            .collect::<Vec<_>>();
        let grammar = self.grammar.iter().copied().collect::<Vec<_>>();
        schema::lexical_response(&categories, &grammar, self.sources.len())
    }

    pub fn readiness_probe() -> Self {
        Self {
            categories: vec![],
            grammar: BTreeSet::new(),
            sources: BTreeSet::from([(2, 7), (3, 9)]),
            domain_hints: vec![],
        }
    }

    pub fn draft_from_response(&self, response: &LexicalResponse) -> Result<LexicalDraft> {
        let mut draft = match response.proposals.as_slice() {
            [] => LexicalDraft {
                decision: Decision::Defer,
                kind: None,
                expression_subtype: None,
                senses: vec![],
                related_sources: vec![],
                editorial_note: response.editorial_note.clone(),
            },
            [proposal] => {
                let (kind, expression_subtype) =
                    schema::classification_parts(&proposal.classification).ok_or(
                        LexicalDraftError::Shape("choose a supported classification"),
                    )?;
                let pairs = self.sources.iter().copied().collect::<Vec<_>>();
                let mut related_sources = Vec::new();
                for selector in &proposal.related_source_indices {
                    let pair = selector
                        .checked_sub(1)
                        .and_then(|index| pairs.get(index))
                        .ok_or(LexicalDraftError::Shape(
                            "choose an eligible related source selector",
                        ))?;
                    related_sources.push(SourceClaim {
                        snapshot_id: pair.0,
                        record_id: pair.1,
                    });
                }
                LexicalDraft {
                    decision: Decision::Propose,
                    kind: Some(kind),
                    expression_subtype,
                    senses: proposal.senses.clone(),
                    related_sources,
                    editorial_note: response.editorial_note.clone(),
                }
            }
            _ => {
                return Err(
                    LexicalDraftError::Shape("at most one lexical proposal is permitted").into(),
                );
            }
        };
        self.normalise_sources(&mut draft);
        self.normalise_domains(&mut draft);
        Ok(draft)
    }

    pub fn normalise_domains(&self, draft: &mut LexicalDraft) {
        if draft.decision != Decision::Propose {
            return;
        }
        for sense in &mut draft.senses {
            for hint in &self.domain_hints {
                let Some(root) = domain_category(&self.categories, *hint) else {
                    continue;
                };
                let classified = self.categories.iter().any(|category| {
                    sense.category_ids.contains(&category.id)
                        && category_in_domain(category, root, &self.categories)
                });
                if !classified {
                    continue;
                }
                for gloss in &mut sense.glosses {
                    if let Some(clean) = strip_domain_marker(gloss, hint.marker) {
                        *gloss = clean;
                    }
                }
            }
        }
    }

    pub fn normalise_sources(&self, draft: &mut LexicalDraft) {
        if draft.decision != Decision::Propose {
            return;
        }
        let before = draft.related_sources.len();
        let mut seen = BTreeSet::new();
        draft.related_sources.retain(|source| {
            let pair = (source.snapshot_id, source.record_id);
            !self.sources.contains(&pair) || seen.insert(pair)
        });
        let removed = before - draft.related_sources.len();
        if removed > 0 {
            tracing::info!(
                removed,
                "Deduplicated identical optional lexical source claims"
            );
        }
    }

    pub fn validate(&self, draft: &LexicalDraft) -> Result<()> {
        if draft.editorial_note.trim().is_empty() {
            return Err(LexicalDraftError::Shape("editorial_note must not be blank").into());
        }
        if draft.decision == Decision::Defer {
            if draft.kind.is_some()
                || draft.expression_subtype.is_some()
                || !draft.senses.is_empty()
                || !draft.related_sources.is_empty()
            {
                return Err(LexicalDraftError::Shape(
                    "defer requires null kind/subtype and empty senses/related_sources",
                )
                .into());
            }
            return Ok(());
        }
        let kind = draft
            .kind
            .ok_or(LexicalDraftError::Shape("propose requires kind"))?;
        if draft.senses.is_empty() {
            return Err(LexicalDraftError::Shape("propose requires at least one sense").into());
        }
        if draft.expression_subtype.is_some()
            && !matches!(
                kind,
                EntryKind::Idiom | EntryKind::Proverb | EntryKind::Saying | EntryKind::FixedPhrase
            )
        {
            return Err(LexicalDraftError::Shape(
                "expression_subtype is only valid for idiom, proverb, saying or fixed_phrase",
            )
            .into());
        }
        let mut referenced = BTreeSet::new();
        for source in &draft.related_sources {
            let pair = (source.snapshot_id, source.record_id);
            if !self.sources.contains(&pair) || !referenced.insert(pair) {
                return Err(LexicalDraftError::Source {
                    snapshot_id: pair.0,
                    record_id: pair.1,
                }
                .into());
            }
        }
        for sense in &draft.senses {
            if sense.glosses.is_empty() {
                return Err(
                    LexicalDraftError::Shape("every sense requires at least one gloss").into(),
                );
            }
            check_texts(&sense.glosses, "sense.glosses")?;
            check_texts(&sense.regions, "sense.regions")?;
            check_optional(&sense.definition, "sense.definition")?;
            check_optional(&sense.usage_note, "sense.usage_note")?;
            check_unique(&sense.parts_of_speech, "sense.parts_of_speech")?;
            check_unique(&sense.category_ids, "sense.category_ids")?;
            check_unique(&sense.qualifiers, "sense.qualifiers")?;
            for category in &sense.category_ids {
                if !self
                    .categories
                    .iter()
                    .any(|candidate| candidate.id == *category)
                {
                    return Err(LexicalDraftError::Category { id: category.get() }.into());
                }
            }
            let mut links = HashSet::new();
            for link in &sense.grammar {
                if !self.grammar.contains(&link.pattern_id.get()) {
                    return Err(LexicalDraftError::Grammar {
                        id: link.pattern_id.get(),
                    }
                    .into());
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
    if value
        .as_deref()
        .is_some_and(|value| value.trim().is_empty())
    {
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
        let categories = vec![
            category(
                1,
                "Emergency services",
                "Include: emergency police telephone numbers",
                false,
            ),
            category(2, "Retired emergency", "police emergency", true),
            category(
                3,
                "Food",
                "Include: meals. Exclude: emergency services",
                false,
            ),
        ];
        let candidates = category_candidates(
            &categories,
            &["emergency police telephone number"],
            &["110"],
            &BTreeSet::new(),
            &[],
        );
        assert_eq!(
            candidates
                .iter()
                .map(|category| category.id.get())
                .collect::<Vec<_>>(),
            vec![1]
        );
        let scope = LexicalScope {
            categories: candidates,
            grammar: BTreeSet::new(),
            sources: BTreeSet::new(),
            domain_hints: vec![],
        };
        let contract = scope.schema();
        validate_schema(&contract).unwrap();
        let valid = draft(json!([1]));
        validate_value(&contract, &valid).unwrap();
        scope
            .validate(&serde_json::from_value(valid).unwrap())
            .unwrap();
        let invalid = draft(json!([2]));
        assert!(validate_value(&contract, &invalid).is_err());
        assert!(matches!(
            scope.validate(&serde_json::from_value(invalid).unwrap()),
            Err(CompilerError::LexicalDraft(LexicalDraftError::Category {
                id: 2
            }))
        ));
    }

    #[test]
    fn pinned_taxonomy_contains_a_candidate_for_actual_first_cedict_record() {
        let metadata: Value =
            serde_json::from_str(include_str!("../../../data/metadata.json")).unwrap();
        let categories: Vec<CategoryDefinition> =
            serde_json::from_value(metadata["categories"].clone()).unwrap();
        let candidates = category_candidates(
            &categories,
            &["the emergency number for law enforcement in Mainland China and Taiwan"],
            &["110"],
            &BTreeSet::new(),
            &[],
        );
        assert!(candidates.iter().any(|category| category.id.get() == 204));
        assert!(candidates.len() <= CATEGORY_LIMIT);
    }

    #[test]
    fn semantic_aliases_retrieve_existing_specific_categories_and_ancestors() {
        let metadata: Value =
            serde_json::from_str(include_str!("../../../data/metadata.json")).unwrap();
        let categories: Vec<CategoryDefinition> =
            serde_json::from_value(metadata["categories"].clone()).unwrap();
        for (gloss, specific, parent) in [
            ("terrier", 298, 30),
            ("barbel (fish)", 297, 30),
            ("terriers", 298, 30),
            ("Trisomy 21 (medicine)", 128, 25),
            ("medical emergency number", 204, 59),
            ("osmium (chemistry)", 185, 48),
        ] {
            let hints = domain_hints(&[gloss]);
            let candidates =
                category_candidates(&categories, &[gloss], &[], &BTreeSet::new(), &hints);
            assert!(
                candidates
                    .iter()
                    .any(|category| category.id.get() == specific),
                "{gloss}: missing {specific}"
            );
            assert!(
                candidates
                    .iter()
                    .any(|category| category.id.get() == parent),
                "{gloss}: missing {parent}"
            );
            assert!(candidates.len() <= CATEGORY_LIMIT);
            assert!(candidates.iter().all(|category| !category.retired));
            if gloss == "barbel (fish)" {
                let animal = candidates
                    .iter()
                    .position(|category| category.id.get() == specific)
                    .unwrap();
                assert!(
                    candidates
                        .iter()
                        .position(|category| category.id.get() == 70)
                        .is_none_or(|food| animal < food)
                );
            }
        }
        for &(slug, _) in CATEGORY_ALIASES {
            assert!(
                categories
                    .iter()
                    .any(|category| category.slug == slug && !category.retired),
                "unknown alias target {slug}"
            );
        }
    }

    #[test]
    fn alias_matching_respects_word_and_sense_boundaries() {
        assert!(!alias_categories(&["catalogue", "antique", "dogmatic"]).contains("mammals"));
        assert!(!alias_categories(&["antique"]).contains("insects"));
        assert!(!alias_categories(&["emergency", "number"]).contains("emergency_services"));
        assert!(alias_categories(&["emergency numbers"]).contains("emergency_services"));
        assert!(alias_categories(&["terriers"]).contains("animal_breeds"));
    }

    #[test]
    fn explicit_domain_annotations_prioritise_existing_taxonomy_and_preserve_names() {
        let metadata: Value =
            serde_json::from_str(include_str!("../../../data/metadata.json")).unwrap();
        let categories: Vec<CategoryDefinition> =
            serde_json::from_value(metadata["categories"].clone()).unwrap();
        for (source, form, id, expected) in [
            (
                "(bird species of China) Chinese sparrowhawk (Accipiter soloensis)",
                "赤腹鹰",
                142,
                "Chinese sparrowhawk (Accipiter soloensis)",
            ),
            (
                "(bird species of China) gadwall (Mareca strepera)",
                "赤膀鸭",
                142,
                "gadwall (Mareca strepera)",
            ),
            ("osmium (chemistry)", "锇", 185, "osmium"),
        ] {
            let hints = domain_hints(&[source]);
            let candidates =
                category_candidates(&categories, &[source], &[form], &BTreeSet::new(), &hints);
            assert!(candidates.iter().any(|category| category.id.get() == id));
            let scope = LexicalScope {
                categories: candidates,
                grammar: BTreeSet::new(),
                sources: BTreeSet::new(),
                domain_hints: hints,
            };
            let mut proposal: LexicalDraft = serde_json::from_value(draft(json!([id]))).unwrap();
            proposal.senses[0].glosses = vec![source.to_owned()];
            scope.normalise_domains(&mut proposal);
            assert_eq!(proposal.senses[0].glosses, vec![expected]);
            scope.validate(&proposal).unwrap();
            proposal.senses[0].category_ids.clear();
            proposal.senses[0].glosses = vec![source.to_owned()];
            scope.normalise_domains(&mut proposal);
            assert_eq!(proposal.senses[0].glosses, vec![source]);
        }
        assert!(domain_hints(&["a (chemistry) metaphor"]).is_empty());
        assert!(domain_hints(&["gadwall (Mareca strepera)"]).is_empty());
    }

    #[test]
    fn empty_scope_allows_unclassified_proposal_but_no_invented_links() {
        let scope = LexicalScope {
            categories: vec![],
            grammar: BTreeSet::new(),
            sources: BTreeSet::new(),
            domain_hints: vec![],
        };
        let contract = scope.schema();
        validate_schema(&contract).unwrap();
        let mut value = draft(json!([]));
        validate_value(&contract, &value).unwrap();
        scope
            .validate(&serde_json::from_value(value.clone()).unwrap())
            .unwrap();
        value["senses"][0]["grammar"] = json!([{"pattern_id":0,"role":"slot_filler","note":null}]);
        assert!(validate_value(&contract, &value).is_err());
        assert!(matches!(
            scope.validate(&serde_json::from_value(value).unwrap()),
            Err(CompilerError::LexicalDraft(LexicalDraftError::Grammar {
                id: 0
            }))
        ));
    }

    #[test]
    fn retrieved_grammar_zero_and_exact_source_pair_remain_eligible() {
        let scope = LexicalScope {
            categories: vec![],
            grammar: BTreeSet::from([0]),
            sources: BTreeSet::from([(2, 7)]),
            domain_hints: vec![],
        };
        let mut value = draft(json!([]));
        value["senses"][0]["grammar"] = json!([{"pattern_id":0,"role":"slot_filler","note":null}]);
        value["related_sources"] = json!([{"snapshot_id":2,"record_id":7}]);
        validate_schema(&scope.schema()).unwrap();
        validate_value(&scope.schema(), &value).unwrap();
        scope
            .validate(&serde_json::from_value(value).unwrap())
            .unwrap();
    }

    #[test]
    fn response_uses_one_classification_and_compiler_owned_source_pairs() {
        let scope = LexicalScope::readiness_probe();
        let contract = scope.response_schema();
        let mut value = json!({"proposals":[{
            "classification":"word", "senses":draft(json!([]))["senses"],
            "related_source_indices":[2,1,2]
        }], "editorial_note":"Fixture"});
        validate_schema(&contract).unwrap();
        validate_value(&contract, &value).unwrap();
        let decoded: LexicalResponse = serde_json::from_value(value.clone()).unwrap();
        let result = scope.draft_from_response(&decoded).unwrap();
        assert_eq!(result.kind, Some(EntryKind::Word));
        assert_eq!(result.expression_subtype, None);
        assert_eq!(
            result
                .related_sources
                .iter()
                .map(|source| (source.snapshot_id, source.record_id))
                .collect::<Vec<_>>(),
            vec![(3, 9), (2, 7)]
        );
        scope.validate(&result).unwrap();
        value["proposals"][0]["classification"] = json!("word:chengyu");
        assert!(validate_value(&contract, &value).is_err());
        assert!(
            scope
                .draft_from_response(&serde_json::from_value(value.clone()).unwrap())
                .is_err()
        );
        value["proposals"][0]["classification"] = json!("idiom:chengyu");
        validate_value(&contract, &value).unwrap();
        let result = scope
            .draft_from_response(&serde_json::from_value(value.clone()).unwrap())
            .unwrap();
        assert_eq!(result.kind, Some(EntryKind::Idiom));
        assert_eq!(
            result.expression_subtype,
            Some(zipeek_data_protocol::ExpressionSubtype::Chengyu)
        );
        value["proposals"][0]["related_source_indices"] = json!([3]);
        assert!(validate_value(&contract, &value).is_err());
        assert!(
            scope
                .draft_from_response(&serde_json::from_value(value).unwrap())
                .is_err()
        );
    }

    #[test]
    fn response_deferral_contains_no_proposal_or_source_claims() {
        let scope = LexicalScope::readiness_probe();
        let value = json!({"proposals":[], "editorial_note":"Unresolved meaning"});
        validate_value(&scope.response_schema(), &value).unwrap();
        let result = scope
            .draft_from_response(&serde_json::from_value(value).unwrap())
            .unwrap();
        assert_eq!(result.decision, Decision::Defer);
        assert!(result.kind.is_none() && result.expression_subtype.is_none());
        assert!(result.senses.is_empty() && result.related_sources.is_empty());
        scope.validate(&result).unwrap();
    }

    #[test]
    fn duplicate_source_normalisation_does_not_admit_ineligible_pairs() {
        let scope = LexicalScope {
            categories: vec![],
            grammar: BTreeSet::new(),
            sources: BTreeSet::from([(2, 7), (3, 9)]),
            domain_hints: vec![],
        };
        let mut value = draft(json!([]));
        value["related_sources"] = json!([
            {"snapshot_id":2,"record_id":7}, {"snapshot_id":2,"record_id":7}
        ]);
        let mut decoded = serde_json::from_value::<LexicalDraft>(value.clone()).unwrap();
        assert!(scope.validate(&decoded).is_err());
        scope.normalise_sources(&mut decoded);
        assert_eq!(decoded.related_sources.len(), 1);
        scope.validate(&decoded).unwrap();
        value["related_sources"] = json!([
            {"snapshot_id":2,"record_id":9}, {"snapshot_id":2,"record_id":9}
        ]);
        let mut decoded = serde_json::from_value::<LexicalDraft>(value).unwrap();
        scope.normalise_sources(&mut decoded);
        assert_eq!(decoded.related_sources.len(), 2);
        assert!(scope.validate(&decoded).is_err());
    }

    #[test]
    fn duplicate_source_normalisation_does_not_rewrite_deferrals() {
        let scope = LexicalScope {
            categories: vec![],
            grammar: BTreeSet::new(),
            sources: BTreeSet::from([(2, 7)]),
            domain_hints: vec![],
        };
        let value = json!({"decision":"defer","kind":null,"expression_subtype":null,
            "senses":[],"related_sources":[{"snapshot_id":2,"record_id":7},{"snapshot_id":2,"record_id":7}],
            "editorial_note":"Review"});
        let mut decoded = serde_json::from_value::<LexicalDraft>(value).unwrap();
        scope.normalise_sources(&mut decoded);
        assert_eq!(decoded.related_sources.len(), 2);
        assert!(scope.validate(&decoded).is_err());
    }

    #[test]
    fn lexical_semantics_reject_duplicate_glosses_and_mismatched_source_pairs() {
        let scope = LexicalScope {
            categories: vec![],
            grammar: BTreeSet::new(),
            sources: BTreeSet::from([(2, 7), (3, 9)]),
            domain_hints: vec![],
        };
        let mut value = draft(json!([]));
        value["senses"][0]["glosses"] = json!(["number", "number"]);
        assert!(matches!(
            scope.validate(&serde_json::from_value(value).unwrap()),
            Err(CompilerError::LexicalDraft(LexicalDraftError::Field(
                "sense.glosses"
            )))
        ));
        let mut value = draft(json!([]));
        value["related_sources"] = json!([{"snapshot_id":2,"record_id":9}]);
        assert!(matches!(
            scope.validate(&serde_json::from_value(value).unwrap()),
            Err(CompilerError::LexicalDraft(LexicalDraftError::Source {
                snapshot_id: 2,
                record_id: 9
            }))
        ));
    }
}
