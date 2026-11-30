use std::collections::{BTreeMap, BTreeSet};

use chrono::{DateTime, Duration, Timelike, Utc};

use super::{
    catalog::Exercise,
    error::ScenarioBuildError,
    scenario::{LearningSubject, Scenario, SimulatedActivity},
};

pub(super) const QUALIFYING_SESSION_CREDITS: [usize; 3] = [4, 3, 3];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecognitionProgress {
    pub subject: LearningSubject,
    pub item_index: usize,
    pub qualifying_days: u8,
    pub last_qualifying_date: Option<chrono::NaiveDate>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecognitionProjection {
    pub items: Vec<RecognitionProgress>,
    pub hanzi_stages: [usize; 7],
    pub vocabulary_stages: [usize; 7],
}

pub fn project(scenario: &Scenario) -> Result<RecognitionProjection, ScenarioBuildError> {
    let mut credits = BTreeMap::<(LearningSubject, usize, usize), [usize; 3]>::new();
    let mut seen = BTreeSet::new();
    let mut failures = BTreeSet::new();
    let mut awards = BTreeMap::<(LearningSubject, usize, usize), DateTime<Utc>>::new();

    for session in &scenario.sessions {
        if !(scenario.earliest..=scenario.latest).contains(&session.completed_at) {
            return Err(ScenarioBuildError::ObservationOutOfRange);
        }
        let day = (session.completed_at - scenario.earliest).num_days() as usize;
        let slot = match session.completed_at.hour() {
            8 | 9 => Some(0),
            14 | 15 => Some(1),
            20 | 21 => Some(2),
            _ => None,
        };
        let SimulatedActivity::Practice(attempts) = &session.activity else {
            if let SimulatedActivity::Game(result) = &session.activity {
                if !result.is_valid() {
                    return Err(ScenarioBuildError::InvalidGameResult);
                }
            }
            continue;
        };
        for attempt in attempts {
            let capacity = match attempt.subject {
                LearningSubject::Vocabulary => scenario.configuration.vocabulary_items,
                LearningSubject::Hanzi => scenario.configuration.hanzi_items,
                LearningSubject::Radical => scenario.configuration.radical_items,
                LearningSubject::Grammar => scenario.configuration.grammar_items,
            };
            if attempt.item_index >= capacity {
                return Err(ScenarioBuildError::InvalidItemIndex);
            }
            seen.insert((attempt.subject, attempt.item_index));
            if !attempt.correct {
                failures.insert((attempt.subject, attempt.item_index, day));
            }
            if !attempt.qualifying_recognition {
                continue;
            }
            if !attempt.correct
                || !matches!(attempt.subject, LearningSubject::Hanzi | LearningSubject::Vocabulary)
                || !Exercise::from_slug(attempt.exercise_id)
                    .is_some_and(Exercise::can_credit_recognition)
            {
                return Err(ScenarioBuildError::InvalidRecognition);
            }
            let Some(slot) = slot else {
                return Err(ScenarioBuildError::InvalidRecognition);
            };
            credits.entry((attempt.subject, attempt.item_index, day)).or_default()[slot] += 1;
            if slot == 2 {
                awards.insert((attempt.subject, attempt.item_index, day), session.completed_at);
            }
        }
    }

    for (key, daily) in &credits {
        if *daily != QUALIFYING_SESSION_CREDITS || failures.contains(key) {
            return Err(ScenarioBuildError::InvalidRecognitionDistribution);
        }
    }

    let mut by_item = BTreeMap::<(LearningSubject, usize), Vec<usize>>::new();
    for &(subject, item, day) in credits.keys() {
        by_item.entry((subject, item)).or_default().push(day);
    }

    let mut items = Vec::with_capacity(
        scenario.configuration.hanzi_items + scenario.configuration.vocabulary_items,
    );
    let mut hanzi_stages = [0; 7];
    let mut vocabulary_stages = [0; 7];
    for (subject, total, counts) in [
        (LearningSubject::Hanzi, scenario.configuration.hanzi_items, &mut hanzi_stages),
        (LearningSubject::Vocabulary, scenario.configuration.vocabulary_items, &mut vocabulary_stages),
    ] {
        for index in 0..total {
            let mut days = by_item.remove(&(subject, index)).unwrap_or_default();
            days.sort_unstable();
            if days.is_empty()
                || days.len() > 7
                || !days.windows(2).all(|pair| pair[1] == pair[0] + 1)
            {
                return Err(ScenarioBuildError::InvalidRecognitionStreak);
            }
            let times = days
                .iter()
                .map(|day| {
                    awards
                        .get(&(subject, index, *day))
                        .copied()
                        .ok_or(ScenarioBuildError::MissingAssessment)
                })
                .collect::<Result<Vec<_>, _>>()?;
            if !times.windows(2).all(|pair| pair[1] - pair[0] >= Duration::hours(24)) {
                return Err(ScenarioBuildError::RecognitionTooSoon);
            }
            counts[days.len() - 1] += 1;
            items.push(RecognitionProgress {
                subject,
                item_index: index,
                qualifying_days: days.len() as u8,
                last_qualifying_date: times.last().map(|time| time.date_naive()),
            });
        }
    }

    if hanzi_stages != scenario.stage_counts || vocabulary_stages != scenario.word_stage_counts {
        return Err(ScenarioBuildError::StageMismatch);
    }
    for (subject, expected) in [
        (LearningSubject::Radical, scenario.configuration.radical_items),
        (LearningSubject::Grammar, scenario.configuration.grammar_items),
    ] {
        if seen.iter().filter(|(kind, _)| *kind == subject).count() != expected {
            return Err(ScenarioBuildError::ObservedItemMismatch);
        }
    }

    Ok(RecognitionProjection {
        items,
        hanzi_stages,
        vocabulary_stages,
    })
}

#[cfg(test)]
mod tests {
    use chrono::TimeZone;

    use super::*;
    use crate::scenario::{generate, ScenarioConfiguration};

    fn scenario() -> Scenario {
        let end = Utc.with_ymd_and_hms(2026, 11, 30, 23, 59, 0).single().unwrap();
        generate(ScenarioConfiguration {
            vocabulary_items: 14,
            hanzi_items: 7,
            radical_items: 0,
            grammar_items: 0,
            ..ScenarioConfiguration::default()
        }, end).unwrap()
    }

    #[test]
    fn projection_matches_exact_targets_and_stable_item_identity() {
        let generated = scenario();
        let projection = project(&generated).unwrap();
        assert_eq!(projection.items.len(), 21);
        assert_eq!(projection.hanzi_stages.iter().sum::<usize>(), 7);
        assert_eq!(projection.vocabulary_stages.iter().sum::<usize>(), 14);
        assert!(projection.items.iter().all(|item| (1..=7).contains(&item.qualifying_days)));
        assert!(projection.items.iter().all(|item| item.last_qualifying_date.is_some()));
    }

    #[test]
    fn rejects_qualifying_credit_for_a_non_recognition_exercise() {
        let mut generated = scenario();
        for session in &mut generated.sessions {
            if let SimulatedActivity::Practice(attempts) = &mut session.activity {
                if let Some(attempt) = attempts.iter_mut().find(|attempt| attempt.qualifying_recognition) {
                    attempt.exercise_id = "sentence-translation";
                    break;
                }
            }
        }
        assert_eq!(project(&generated), Err(ScenarioBuildError::InvalidRecognition));
    }

    #[test]
    fn rejects_out_of_range_item_indices() {
        let mut generated = scenario();
        for session in &mut generated.sessions {
            if let SimulatedActivity::Practice(attempts) = &mut session.activity {
                if let Some(attempt) = attempts.first_mut() {
                    attempt.item_index = usize::MAX;
                    break;
                }
            }
        }
        assert_eq!(project(&generated), Err(ScenarioBuildError::InvalidItemIndex));
    }
}
