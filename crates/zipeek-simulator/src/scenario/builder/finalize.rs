use chrono::Duration;

use crate::error::ScenarioBuildError;
use crate::reporting::project_knowledge;
use crate::scheduling::rehearsal;
use crate::scenario::{Scenario, SimulatedActivity, SimulatedSession, verify};
use super::{GenerationPhase, ScenarioBuilder};

impl ScenarioBuilder {
    pub fn finish(mut self) -> Result<Scenario, ScenarioBuildError> {
        if self.phase != GenerationPhase::Finished {
            return Err(ScenarioBuildError::Incomplete);
        }
        for ((day, slot), mut attempts) in self.events {
            for index in (1..attempts.len()).rev() {
                let selected = self.rng.bound(index + 1);
                attempts.swap(index, selected);
            }
            self.correct_recognitions += attempts
                .iter()
                .filter(|attempt| attempt.qualifying_recognition)
                .count();
            self.failed_attempts += attempts.iter().filter(|attempt| !attempt.correct).count();
            let (time_band, minute_offset) = match slot {
                0 | 3..=5 => (0, self.rng.bound(60) as i64),
                1 | 6..=7 => (1, self.rng.bound(60) as i64),
                2 => (2, 20),
                _ => (2, ((slot - 8) * 10) as i64),
            };
            self.sessions.push(SimulatedSession {
                completed_at: self.earliest
                    + Duration::days(day as i64)
                    + Duration::hours(
                        8 + i64::from(self.configuration.session_spacing_hours) * time_band,
                    )
                    + Duration::minutes(minute_offset),
                activity: SimulatedActivity::Practice(attempts),
            });
        }
        for ((day, slot), attempts) in self.rehearsal_events {
            for batch in attempts.chunks(rehearsal::SESSION_ATTEMPT_LIMIT) {
                self.failed_attempts += batch.iter().filter(|attempt| !attempt.correct).count();
                self.sessions.push(SimulatedSession {
                    completed_at: self.earliest
                        + Duration::days(day as i64)
                        + Duration::hours(
                            9 + i64::from(self.configuration.session_spacing_hours) * slot as i64,
                        ),
                    activity: SimulatedActivity::Practice(batch.to_vec()),
                });
            }
        }
        self.sessions.sort_by_key(|session| session.completed_at);
        if self
            .sessions
            .iter()
            .any(|session| session.completed_at > self.end)
        {
            return Err(ScenarioBuildError::OutsideTimeline);
        }
        let knowledge_preview = if self.configuration.repeated_practice {
            Some(project_knowledge(&self.sessions)?)
        } else {
            None
        };
        let scenario = Scenario {
            configuration: self.configuration,
            sessions: self.sessions,
            stage_counts: self.stage_counts,
            word_stage_counts: self.word_stage_counts,
            earliest: self.earliest,
            latest: self.end,
            correct_recognitions: self.correct_recognitions,
            failed_attempts: self.failed_attempts,
            game_visits: self.game_visits,
            knowledge_preview,
        };
        verify(&scenario)?;
        Ok(scenario)
    }
}
