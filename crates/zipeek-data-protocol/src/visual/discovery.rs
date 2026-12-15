use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;

use super::*;

const FAMILY_CANDIDATE_LIMIT: usize = 24;
const REPRESENTATION_CANDIDATE_LIMIT: usize = 8;
const DISCOVERY_TEXT_BUDGET: usize = 12_000;

#[derive(Debug, Serialize)]
pub struct VisualFamilyCandidate<'a> {
    pub family_id: &'a str,
    pub label: &'a str,
    pub definition: &'a str,
}

impl<'a> From<&'a VisualFamily> for VisualFamilyCandidate<'a> {
    fn from(family: &'a VisualFamily) -> Self {
        Self {
            family_id: &family.family_id,
            label: &family.label,
            definition: &family.definition,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct VisualRepresentationCandidate<'a> {
    pub representation_id: &'a str,
    pub representation_kind: RepresentationKind,
    pub visual_subject: &'a str,
    pub family_ids: &'a [String],
}

impl<'a> From<&'a VisualRepresentation> for VisualRepresentationCandidate<'a> {
    fn from(record: &'a VisualRepresentation) -> Self {
        Self {
            representation_id: &record.representation_id,
            representation_kind: record.representation_kind,
            visual_subject: &record.visual_subject,
            family_ids: &record.family_ids,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct VisualDiscovery<'a> {
    pub families: Vec<VisualFamilyCandidate<'a>>,
    pub representations: Vec<VisualRepresentationCandidate<'a>>,
}

impl VisualDiscovery<'_> {
    pub fn validate_references(&self, draft: &VisualAssessmentDraft) -> Result<(), VisualError> {
        let ids: BTreeSet<_> = self.families.iter().map(|family| family.family_id).collect();
        for representation in &draft.representations {
            for id in &representation.existing_family_ids {
                if !ids.contains(id.as_str()) {
                    return Err(VisualError::Family(id.clone()));
                }
            }
        }
        Ok(())
    }
}

fn tokens(text: &str) -> BTreeSet<String> {
    text.split(|character: char| !character.is_alphanumeric())
        .map(str::to_lowercase)
        .filter(|word| {
            word.chars().count() >= 3
                && !matches!(word.as_str(),
                    "the" | "and" | "for" | "with" | "from" | "that" | "this" | "into"
                    | "one" | "such" | "other" | "visual" | "visually" | "depiction"
                    | "depictions" | "confusable" | "person" | "showing")
        })
        .collect()
}

fn overlap(query: &BTreeSet<String>, text: &str) -> usize {
    tokens(text).intersection(query).count()
}

fn family_cost(family: &VisualFamily) -> usize {
    family.family_id.len() + family.label.len() + family.definition.len()
}

impl VisualDataset {
    pub fn discover(&self, input: &VisualInput) -> Result<VisualDiscovery<'_>, VisualError> {
        let query = tokens(&input.family_search_text());
        let families_by_id: BTreeMap<_, _> = self.families.iter()
            .map(|family| (family.family_id.as_str(), family)).collect();
        let mut ranked_representations: Vec<_> = self.representations.iter()
            .filter_map(|record| {
                let score = overlap(&query, &record.visual_subject);
                (score > 0).then_some((score, record))
            }).collect();
        ranked_representations.sort_unstable_by(|(left_score, left), (right_score, right)| {
            right_score.cmp(left_score).then_with(|| left.representation_id.cmp(&right.representation_id))
        });
        let mut family_ids = BTreeSet::new();
        let mut representations = Vec::new();
        let mut bytes = 0;
        for (_, record) in ranked_representations {
            if representations.len() == REPRESENTATION_CANDIDATE_LIMIT {
                break;
            }
            let additional: Vec<_> = record.family_ids.iter()
                .map(String::as_str)
                .filter(|id| !family_ids.contains(id))
                .collect();
            if family_ids.len() + additional.len() > FAMILY_CANDIDATE_LIMIT {
                continue;
            }
            let mut cost = record.representation_id.len() + record.visual_subject.len()
                + record.family_ids.iter().map(String::len).sum::<usize>();
            for id in &additional {
                let family = families_by_id.get(id).ok_or_else(|| VisualError::Family((*id).to_owned()))?;
                cost += family_cost(family);
            }
            if bytes + cost > DISCOVERY_TEXT_BUDGET {
                continue;
            }
            bytes += cost;
            family_ids.extend(additional);
            representations.push(VisualRepresentationCandidate::from(record));
        }
        let mut ranked_families: Vec<_> = self.families.iter().filter_map(|family| {
            let label_score = overlap(&query, &family.label)
                + family.aliases.iter().map(|alias| overlap(&query, alias)).sum::<usize>();
            let score = 4 * label_score + overlap(&query, &family.definition);
            (score > 0).then_some((score, family))
        }).collect();
        ranked_families.sort_unstable_by(|(left_score, left), (right_score, right)| {
            right_score.cmp(left_score).then_with(|| left.family_id.cmp(&right.family_id))
        });
        for (_, family) in ranked_families {
            if family_ids.len() == FAMILY_CANDIDATE_LIMIT {
                break;
            }
            let cost = family_cost(family);
            if bytes + cost <= DISCOVERY_TEXT_BUDGET && family_ids.insert(family.family_id.as_str()) {
                bytes += cost;
            }
        }
        let families = family_ids.into_iter().map(|id| {
            families_by_id.get(id).copied().map(VisualFamilyCandidate::from)
                .ok_or_else(|| VisualError::Family(id.to_owned()))
        }).collect::<Result<Vec<_>, _>>()?;
        Ok(VisualDiscovery { families, representations })
    }
}
