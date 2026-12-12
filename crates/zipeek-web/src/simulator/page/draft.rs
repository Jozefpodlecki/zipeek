use std::rc::Rc;

use chrono::{Duration, Utc};
use yew::Reducible;
use zipeek_simulator::ScenarioConfiguration;

use super::setup::RunSpecification;

#[derive(Clone, PartialEq, Eq)]
pub struct SimulatorDraft {
    pub configuration: ScenarioConfiguration,
    pub seed_text: String,
    pub end_date: String,
}

impl Default for SimulatorDraft {
    fn default() -> Self {
        let configuration = ScenarioConfiguration {
            repeated_practice: true,
            practice_duration_minutes: 15,
            ..ScenarioConfiguration::default()
        };
        Self {
            seed_text: configuration.seed.to_string(),
            end_date: (Utc::now() - Duration::days(1))
                .format("%Y-%m-%d")
                .to_string(),
            configuration,
        }
    }
}

impl SimulatorDraft {
    pub fn specification(&self) -> Result<RunSpecification, String> {
        RunSpecification::parse(
            self.configuration,
            &self.seed_text,
            &self.end_date,
            Utc::now(),
        )
    }
}

pub enum DraftAction {
    Months(usize),
    Vocabulary(usize),
    Hanzi(usize),
    Radicals(usize),
    Grammar(usize),
    SessionSpacing(usize),
    PracticeDuration(usize),
    RevisitMin(usize),
    RevisitMax(usize),
    SmallScenario,
    Seed(String),
    EndDate(String),
    RecognitionPreset([u8; 7]),
    RecognitionWeight(usize, usize),
    ExerciseWeight(usize, usize),
    GameWeight(usize, usize),
}

impl Reducible for SimulatorDraft {
    type Action = DraftAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let mut next = (*self).clone();
        let configuration = &mut next.configuration;
        match action {
            DraftAction::Months(value) => configuration.months = value as u8,
            DraftAction::Vocabulary(value) => configuration.vocabulary_items = value,
            DraftAction::Hanzi(value) => configuration.hanzi_items = value,
            DraftAction::Radicals(value) => configuration.radical_items = value,
            DraftAction::Grammar(value) => configuration.grammar_items = value,
            DraftAction::SessionSpacing(value) => configuration.session_spacing_hours = value as u8,
            DraftAction::PracticeDuration(value) => {
                configuration.practice_duration_minutes = value as u8
            }
            DraftAction::RevisitMin(value) => {
                configuration.revisit_min_days = value as u8;
                configuration.revisit_max_days = configuration.revisit_max_days.max(value as u8);
            }
            DraftAction::RevisitMax(value) => {
                configuration.revisit_max_days = value as u8;
                configuration.revisit_min_days = configuration.revisit_min_days.min(value as u8);
            }
            DraftAction::SmallScenario => {
                configuration.months = 1;
                configuration.vocabulary_items = 25;
                configuration.hanzi_items = 25;
                configuration.radical_items = 5;
                configuration.grammar_items = 5;
            }
            DraftAction::Seed(value) => next.seed_text = value,
            DraftAction::EndDate(value) => next.end_date = value,
            DraftAction::RecognitionPreset(weights) => configuration.stage_weights = weights,
            DraftAction::RecognitionWeight(index, value) => {
                if index >= configuration.stage_weights.len() || value > 100 {
                    return self;
                }
                configuration.stage_weights =
                    rebalance(configuration.stage_weights, index, value as u8);
            }
            DraftAction::ExerciseWeight(index, value) => {
                let Some(weight) = configuration.activity_distribution.exercises.get_mut(index)
                else {
                    return self;
                };
                *weight = value.min(100) as u16;
            }
            DraftAction::GameWeight(index, value) => {
                let Some(weight) = configuration.activity_distribution.games.get_mut(index) else {
                    return self;
                };
                *weight = value.min(100) as u16;
            }
        }
        Rc::new(next)
    }
}

fn rebalance(weights: [u8; 7], selected: usize, value: u8) -> [u8; 7] {
    let available = 100_usize - usize::from(value);
    let existing = weights
        .iter()
        .enumerate()
        .filter(|(index, _)| *index != selected)
        .map(|(_, weight)| usize::from(*weight))
        .sum::<usize>();
    let mut next = [0_u8; 7];
    next[selected] = value;
    let mut fractions = Vec::with_capacity(6);
    let mut allocated = 0;
    for index in 0..7 {
        if index == selected {
            continue;
        }
        let numerator = if existing == 0 {
            available
        } else {
            usize::from(weights[index]) * available
        };
        let denominator = if existing == 0 { 6 } else { existing };
        next[index] = (numerator / denominator) as u8;
        allocated += usize::from(next[index]);
        fractions.push((index, numerator % denominator));
    }
    fractions.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    for (index, _) in fractions.into_iter().take(available - allocated) {
        next[index] += 1;
    }
    next
}
