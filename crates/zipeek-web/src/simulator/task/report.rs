use std::collections::BTreeMap;
use zipeek_simulator::{Scenario, SimulatedActivity};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActivityOutcome {
    pub label: String,
    pub correct: usize,
    pub total: usize,
}

impl ActivityOutcome {
    pub fn accuracy(&self) -> f64 {
        self.correct as f64 / self.total.max(1) as f64
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScenarioReport {
    pub practice_sessions: usize,
    pub exercises: Vec<ActivityOutcome>,
    pub games: Vec<ActivityOutcome>,
}

impl ScenarioReport {
    pub fn prepare(scenario: &Scenario) -> Self {
        let mut practice_sessions = 0;
        let mut exercises = BTreeMap::<&str, (usize, usize)>::new();
        let mut games = BTreeMap::<&str, (usize, usize)>::new();
        for session in &scenario.sessions {
            match &session.activity {
                SimulatedActivity::Practice(attempts) => {
                    practice_sessions += 1;
                    for attempt in attempts {
                        let counts = exercises
                            .entry(zipeek_exercises::definition::exercise_title(
                                attempt.exercise_id,
                            ))
                            .or_default();
                        counts.0 += usize::from(attempt.correct);
                        counts.1 += 1;
                    }
                }
                SimulatedActivity::Game(result) => {
                    let counts = games.entry(result.game().title()).or_default();
                    counts.0 += result.correct_rounds();
                    counts.1 += result.round_count();
                }
            }
        }
        Self {
            practice_sessions,
            exercises: outcomes(exercises),
            games: outcomes(games),
        }
    }
}

fn outcomes(counts: BTreeMap<&str, (usize, usize)>) -> Vec<ActivityOutcome> {
    counts
        .into_iter()
        .map(|(label, (correct, total))| ActivityOutcome {
            label: label.to_owned(),
            correct,
            total,
        })
        .collect()
}
