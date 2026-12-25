use std::collections::{BTreeMap, BTreeSet};

use super::{LearningItem, assessment::*};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MaterialSelectionPolicy {
    pub cache_capacity: usize,
    pub refill_size: usize,
    pub reinforcement_limit: usize,
    pub cooldown_rounds: usize,
}

impl Default for MaterialSelectionPolicy {
    fn default() -> Self {
        Self {
            cache_capacity: 128,
            refill_size: 64,
            reinforcement_limit: 2,
            cooldown_rounds: 1,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct ItemPriority {
    assessments: usize,
    presentations: usize,
    last_presented: Option<usize>,
    pending: bool,
    consecutive: usize,
    cooldown_until: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MaterialPriorities {
    items: BTreeMap<LearningItem, ItemPriority>,
    events: BTreeSet<String>,
    round: usize,
}

impl MaterialPriorities {
    pub fn assess(
        &mut self,
        event: &str,
        evidence: &[AssessmentEvidence],
        capability: AssessmentCapability,
    ) {
        if !self.events.insert(event.to_owned()) {
            return;
        }
        let mut assessed = BTreeMap::<LearningItem, bool>::new();
        for evidence in evidence
            .iter()
            .filter(|evidence| evidence.capability == capability && evidence.valid())
        {
            let Some(item) = &evidence.item else {
                continue;
            };
            let pending = evidence.verdict != ExerciseVerdict::Correct
                || evidence.mistakes > 0 || evidence.hints > 0 || evidence.assisted;
            *assessed.entry(item.clone()).or_default() |= pending;
        }
        for (item, pending) in assessed {
            let priority = self.items.entry(item).or_default();
            priority.assessments = priority.assessments.saturating_add(1);
            priority.pending = pending;
            if !priority.pending {
                priority.consecutive = 0;
            }
        }
    }

    pub fn assess_recorded(
        &mut self,
        event: &str,
        evidence: AssessmentEvidence,
        capability: AssessmentCapability,
    ) {
        if evidence.item.as_ref().is_some_and(|item| {
            self.items
                .get(item)
                .is_none_or(|priority| priority.assessments == 0)
        }) {
            self.assess(event, &[evidence], capability);
        }
    }

    pub fn assessed(&self) -> BTreeSet<LearningItem> {
        self.items
            .iter()
            .filter(|(_, priority)| priority.assessments > 0)
            .map(|(item, _)| item.clone())
            .collect()
    }

    pub fn pending(&self) -> BTreeSet<LearningItem> {
        self.items
            .iter()
            .filter(|(_, priority)| priority.pending)
            .map(|(item, _)| item.clone())
            .collect()
    }

    pub fn presented(&mut self, items: &[LearningItem], policy: MaterialSelectionPolicy) {
        for item in items.iter().collect::<BTreeSet<_>>() {
            let priority = self.items.entry(item.clone()).or_default();
            let consecutive = priority
                .last_presented
                .is_some_and(|previous| previous.saturating_add(1) == self.round);
            priority.consecutive = if priority.pending {
                if consecutive {
                    priority.consecutive.saturating_add(1)
                } else {
                    1
                }
            } else {
                0
            };
            if priority.consecutive >= policy.reinforcement_limit.max(1) {
                priority.cooldown_until = self
                    .round
                    .saturating_add(policy.cooldown_rounds)
                    .saturating_add(1);
                priority.consecutive = 0;
            }
            priority.presentations = priority.presentations.saturating_add(1);
            priority.last_presented = Some(self.round);
        }
        self.round = self.round.saturating_add(1);
    }

    pub fn select(
        &self,
        candidates: impl IntoIterator<Item = LearningItem>,
        width: usize,
        seed: u64,
    ) -> Vec<LearningItem> {
        if width == 0 {
            return Vec::new();
        }
        let mut candidates = candidates
            .into_iter()
            .filter(LearningItem::valid)
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        let width = width.min(candidates.len());
        candidates.sort_by_key(|item| {
            let priority = self.items.get(item);
            (
                priority.and_then(|priority| priority.last_presented),
                seeded_rank(seed, item),
                item.clone(),
            )
        });
        let mut groups: [Vec<LearningItem>; 4] = Default::default();
        for item in candidates {
            let category = match self.items.get(&item) {
                Some(priority) if priority.pending && self.round >= priority.cooldown_until => 0,
                None => 1,
                Some(priority) if priority.presentations == 0 && priority.assessments == 0 => 1,
                Some(priority) if !priority.pending => 2,
                _ => 3,
            };
            groups[category].push(item);
        }
        let mut result = Vec::new();
        let schedule = if width == 1 {
            if self.round.is_multiple_of(2) {
                vec![0]
            } else {
                vec![1, 2]
            }
        } else {
            let weights = [2, 1, 1];
            let mut quotas = weights.map(|weight| width * weight / 4);
            let residual = width - quotas.iter().sum::<usize>();
            let mut remainders = (0..3).collect::<Vec<_>>();
            remainders.sort_by_key(|index| {
                (
                    std::cmp::Reverse(width * weights[*index] % 4),
                    (index + 3 - self.round % 3) % 3,
                )
            });
            for index in remainders.into_iter().take(residual) {
                quotas[index] += 1;
            }
            if quotas[0] == width {
                quotas[0] -= 1;
                quotas[1] += 1;
            }
            if quotas[0] == 0 {
                quotas[0] = 1;
                let donor = if quotas[1] > quotas[2] { 1 } else { 2 };
                quotas[donor] -= 1;
            }
            (0..3)
                .flat_map(|index| std::iter::repeat_n(index, quotas[index]))
                .collect()
        };
        for category in schedule {
            if result.len() == width {
                break;
            }
            if !groups[category].is_empty() {
                result.push(groups[category].remove(0));
            }
        }
        while result.len() < width {
            let reserve_alternative = width >= 2
                && !result.is_empty()
                && result.iter().all(|item| {
                    self.items
                        .get(item)
                        .is_some_and(|priority| priority.pending)
                });
            let order = if reserve_alternative {
                [1, 2, 0, 3]
            } else {
                [0, 1, 2, 3]
            };
            let Some(category) = order.into_iter().find(|index| !groups[*index].is_empty()) else {
                break;
            };
            result.push(groups[category].remove(0));
        }
        result
    }
}

fn seeded_rank(seed: u64, item: &LearningItem) -> u64 {
    let mut hash = 0xcbf29ce484222325_u64;
    for byte in seed
        .to_le_bytes()
        .into_iter()
        .chain(item.domain().bytes())
        .chain(item.key().bytes())
    {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

#[cfg(test)]
mod tests {
    use super::*;

    fn evidence(id: i32, correct: bool) -> AssessmentEvidence {
        AssessmentEvidence {
            capability: AssessmentCapability::VocabularyMeaningMatching,
            target: id.to_string(),
            item: Some(LearningItem::Vocabulary(id)),
            recognition_validated: false,
            verdict: if correct {
                ExerciseVerdict::Correct
            } else {
                ExerciseVerdict::PartiallyCorrect
            },
            attempts: 2,
            mistakes: u16::from(!correct),
            hints: 0,
            assisted: false,
        }
    }

    #[test]
    fn quotas_reinforce_recovered_errors_and_deduplicate_events() {
        let mut priorities = MaterialPriorities::default();
        let evidence = [evidence(1, false), evidence(2, false), evidence(3, true)];
        priorities.assess(
            "step",
            &evidence,
            AssessmentCapability::VocabularyMeaningMatching,
        );
        let snapshot = priorities.clone();
        priorities.assess(
            "step",
            &evidence,
            AssessmentCapability::VocabularyMeaningMatching,
        );
        assert_eq!(priorities, snapshot);
        let chosen = priorities.select((1..=9).map(LearningItem::Vocabulary), 4, 7);
        assert!(chosen.contains(&LearningItem::Vocabulary(1)));
        assert!(chosen.contains(&LearningItem::Vocabulary(2)));
        assert!(chosen.contains(&LearningItem::Vocabulary(3)));
        assert_eq!(chosen.len(), 4);
        assert_eq!(
            chosen,
            priorities.select((1..=9).rev().map(LearningItem::Vocabulary), 4, 7)
        );
    }

    #[test]
    fn repeated_item_observations_preserve_ambiguity_independently_of_order() {
        let mut first = MaterialPriorities::default();
        let mut second = MaterialPriorities::default();
        first.assess("event", &[evidence(1, false), evidence(1, true)], AssessmentCapability::VocabularyMeaningMatching);
        second.assess("event", &[evidence(1, true), evidence(1, false)], AssessmentCapability::VocabularyMeaningMatching);
        assert_eq!(first, second);
        assert!(first.pending().contains(&LearningItem::Vocabulary(1)));
    }

    #[test]
    fn cooldown_preserves_pending_and_can_fall_back_without_alternatives() {
        let mut priorities = MaterialPriorities::default();
        priorities.assess(
            "error",
            &[evidence(1, false)],
            AssessmentCapability::VocabularyMeaningMatching,
        );
        let item = LearningItem::Vocabulary(1);
        let policy = MaterialSelectionPolicy::default();
        priorities.presented(std::slice::from_ref(&item), policy);
        priorities.presented(std::slice::from_ref(&item), policy);
        let alternative = LearningItem::Vocabulary(2);
        assert_eq!(
            priorities.select([item.clone(), alternative.clone()], 1, 7),
            [alternative.clone()]
        );
        assert_eq!(priorities.select([item.clone()], 1, 7), [item.clone()]);
        assert!(priorities.pending().contains(&item));
        priorities.presented(&[alternative], policy);
        priorities.assess(
            "clean",
            &[evidence(1, true)],
            AssessmentCapability::VocabularyMeaningMatching,
        );
        assert!(priorities.pending().is_empty());
    }

    #[test]
    fn assessment_is_not_exposure_and_capabilities_are_separate() {
        let mut priorities = MaterialPriorities::default();
        priorities.assess(
            "typing",
            &[evidence(1, false)],
            AssessmentCapability::HanziTyping,
        );
        assert!(priorities.pending().is_empty());
        priorities.assess(
            "matching",
            &[evidence(1, false)],
            AssessmentCapability::VocabularyMeaningMatching,
        );
        assert_eq!(
            priorities.items[&LearningItem::Vocabulary(1)].presentations,
            0
        );
        assert_ne!(
            seeded_rank(7, &LearningItem::Vocabulary(1)),
            seeded_rank(7 + (1_u64 << 32), &LearningItem::Vocabulary(1))
        );
    }
}

#[cfg(test)]
mod fairness_tests {
    use super::*;

    #[test]
    fn missing_unseen_category_still_reserves_a_due_alternative() {
        let mut priorities = MaterialPriorities::default();
        for id in 1..=4 {
            priorities.items.insert(
                LearningItem::Vocabulary(id),
                ItemPriority {
                    assessments: 1,
                    pending: id != 4,
                    ..Default::default()
                },
            );
        }
        let selected = priorities.select((1..=4).map(LearningItem::Vocabulary), 2, 0);
        assert!(selected.contains(&LearningItem::Vocabulary(4)));
        assert_eq!(priorities.select([], 0, 0), []);
        assert_eq!(
            priorities
                .select([LearningItem::Vocabulary(1)], usize::MAX, 0)
                .len(),
            1
        );
    }

    #[test]
    fn recorded_assessment_cannot_replace_current_evidence_or_create_exposure() {
        let mut priorities = MaterialPriorities::default();
        let item = LearningItem::Vocabulary(1);
        priorities.items.insert(
            item.clone(),
            ItemPriority {
                assessments: 1,
                pending: false,
                ..Default::default()
            },
        );
        let evidence = AssessmentEvidence {
            capability: AssessmentCapability::VocabularyMeaningMatching,
            target: "one".into(),
            item: Some(item.clone()),
            recognition_validated: false,
            verdict: ExerciseVerdict::Incorrect,
            attempts: 1,
            mistakes: 1,
            hints: 0,
            assisted: false,
        };
        priorities.assess_recorded(
            "older",
            evidence,
            AssessmentCapability::VocabularyMeaningMatching,
        );
        assert!(priorities.pending().is_empty());
        assert_eq!(priorities.items[&item].presentations, 0);
    }
}
