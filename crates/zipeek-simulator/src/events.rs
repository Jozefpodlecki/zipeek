use chrono::{DateTime, Utc};

use crate::{
    games::GameResult,
    scenario::{Scenario, SimulatedActivity, SimulatedAttempt},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct EventSequence(usize);

impl EventSequence {
    pub const fn index(self) -> usize {
        self.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PracticeCompleted<'a> {
    pub attempts: &'a [SimulatedAttempt],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GameCompleted<'a> {
    pub result: &'a GameResult,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SimulationEventKind<'a> {
    PracticeCompleted(PracticeCompleted<'a>),
    GameCompleted(GameCompleted<'a>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SimulationEvent<'a> {
    pub sequence: EventSequence,
    pub occurred_at: DateTime<Utc>,
    pub started_at: DateTime<Utc>,
    pub kind: SimulationEventKind<'a>,
}

impl Scenario {
    pub fn events(&self) -> impl ExactSizeIterator<Item = SimulationEvent<'_>> + '_ {
        self.sessions.iter().enumerate().map(|(index, session)| {
            let kind = match &session.activity {
                SimulatedActivity::Practice(attempts) => {
                    SimulationEventKind::PracticeCompleted(PracticeCompleted { attempts })
                }
                SimulatedActivity::Game(result) => {
                    SimulationEventKind::GameCompleted(GameCompleted { result })
                }
            };
            SimulationEvent {
                sequence: EventSequence(index),
                occurred_at: session.completed_at,
                started_at: if matches!(kind, SimulationEventKind::PracticeCompleted(_)) {
                    (session.completed_at
                        - chrono::Duration::minutes(i64::from(
                            self.configuration.practice_duration_minutes,
                        )))
                    .max(self.earliest)
                } else {
                    session.completed_at
                },
                kind,
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use chrono::{TimeZone, Utc};

    use super::*;
    use crate::scenario::{ScenarioConfiguration, generate};

    #[test]
    fn virtual_practice_duration_does_not_change_completion_order() {
        let end = Utc
            .with_ymd_and_hms(2026, 11, 30, 23, 59, 0)
            .single()
            .unwrap();
        let config = ScenarioConfiguration {
            months: 1,
            practice_duration_minutes: 15,
            ..ScenarioConfiguration::default()
        };
        let scenario = generate(config, end).unwrap();
        let baseline = generate(
            ScenarioConfiguration {
                practice_duration_minutes: 0,
                ..config
            },
            end,
        )
        .unwrap();
        assert_eq!(scenario.sessions, baseline.sessions);
        for event in scenario.events() {
            assert!(event.started_at >= scenario.earliest);
            assert!(event.started_at <= event.occurred_at);
            if matches!(event.kind, SimulationEventKind::PracticeCompleted(_)) {
                assert_eq!(
                    event.started_at,
                    (event.occurred_at - chrono::Duration::minutes(15)).max(scenario.earliest)
                );
            } else {
                assert_eq!(event.started_at, event.occurred_at);
            }
        }
    }

    #[test]
    fn replay_events_preserve_order_and_game_results() {
        let end = Utc
            .with_ymd_and_hms(2026, 11, 30, 23, 59, 0)
            .single()
            .unwrap();
        let scenario = generate(ScenarioConfiguration::default(), end).unwrap();
        let events = scenario.events().collect::<Vec<_>>();

        assert_eq!(events.len(), scenario.sessions.len());
        assert!(events.windows(2).all(|pair| {
            pair[0].sequence < pair[1].sequence && pair[0].occurred_at <= pair[1].occurred_at
        }));
        assert_eq!(
            events
                .iter()
                .filter(|event| matches!(event.kind, SimulationEventKind::GameCompleted(_)))
                .count(),
            scenario.game_visits,
        );
        assert!(events.iter().all(|event| match event.kind {
            SimulationEventKind::PracticeCompleted(PracticeCompleted { attempts }) =>
                !attempts.is_empty(),
            SimulationEventKind::GameCompleted(GameCompleted { result }) => result.is_valid(),
        }));
    }
}
