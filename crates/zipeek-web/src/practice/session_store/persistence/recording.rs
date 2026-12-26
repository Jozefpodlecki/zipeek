use zipeek_application::practice::session::RecordingPreference;
use zipeek_browser::time::LearningClock;
use zipeek_pedagogy::learning::LearningTime;

use super::super::PracticeSessionError;
use super::PracticeSessionStore;
use crate::practice::history::recording_preference;

impl PracticeSessionStore {
    pub(super) fn recording_enabled(&self) -> Result<bool, PracticeSessionError> {
        self.ensure_current()?;
        Ok(
            recording_preference(&self.preferences).map_err(PracticeSessionError::Storage)?
                == RecordingPreference::Enabled,
        )
    }

    pub(super) fn capture_time(
        &self,
        timestamp: i64,
    ) -> Result<LearningTime, PracticeSessionError> {
        self.ensure_current()?;
        LearningClock::capture(timestamp)
            .map_err(|error| PracticeSessionError::Storage(error.to_string()))
    }
}
