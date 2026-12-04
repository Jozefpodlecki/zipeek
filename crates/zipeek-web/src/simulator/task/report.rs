use std::{collections::BTreeMap, rc::Rc};
use zipeek_simulator::{Scenario, SimulatedActivity};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SessionCounts {
    pub practice: usize,
    pub games: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MonthlyActivity {
    pub month: String,
    pub counts: SessionCounts,
    pub total: usize,
    pub height_percent: u8,
    pub game_share_percent: u8,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StageColumn {
    pub stage: usize,
    pub items: usize,
    pub height_percent: u8,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StageSeries {
    pub total: usize,
    pub columns: [StageColumn; 7],
}

impl StageSeries {
    pub fn prepare(counts: [usize; 7]) -> Self {
        let maximum = counts.iter().copied().max().unwrap_or(1).max(1);
        Self {
            total: counts.iter().sum(),
            columns: std::array::from_fn(|index| StageColumn {
                stage: index + 1,
                items: counts[index],
                height_percent: (counts[index] as u128 * 100 / maximum as u128) as u8,
            }),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScenarioReport {
    pub practice_sessions: usize,
    pub monthly_activity: Rc<[MonthlyActivity]>,
    pub hanzi_stages: StageSeries,
    pub vocabulary_stages: StageSeries,
}

impl ScenarioReport {
    pub fn prepare(scenario: &Scenario) -> Self {
        let mut months = BTreeMap::<String, SessionCounts>::new();
        let mut practice_sessions = 0;
        for session in &scenario.sessions {
            let counts = months
                .entry(session.completed_at.format("%Y-%m").to_string())
                .or_default();
            match session.activity {
                SimulatedActivity::Practice(_) => {
                    counts.practice += 1;
                    practice_sessions += 1;
                }
                SimulatedActivity::Game(_) => counts.games += 1,
            }
        }
        let maximum = months
            .values()
            .map(|counts| counts.practice + counts.games)
            .max()
            .unwrap_or(1)
            .max(1);
        let monthly_activity = months
            .into_iter()
            .map(|(month, counts)| {
                let total = counts.practice + counts.games;
                MonthlyActivity {
                    month,
                    counts,
                    total,
                    height_percent: (total as u128 * 100 / maximum as u128) as u8,
                    game_share_percent: (counts.games as u128 * 100)
                        .checked_div(total as u128)
                        .unwrap_or_default() as u8,
                }
            })
            .collect::<Vec<_>>()
            .into();
        Self {
            practice_sessions,
            monthly_activity,
            hanzi_stages: StageSeries::prepare(scenario.stage_counts),
            vocabulary_stages: StageSeries::prepare(scenario.word_stage_counts),
        }
    }
}
