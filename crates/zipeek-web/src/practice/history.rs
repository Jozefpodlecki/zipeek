use zipeek_application::practice::session::RecordingPreference;
use zipeek_browser::time::LearningClock;

use web_sys::Storage;

use crate::settings::PreferencesStore;

use crate::practice::session_store::{PracticeSessionError};
use zipeek_application::practice::session::{PracticeSession};

pub fn recording_preference(storage: &Storage) -> Result<RecordingPreference, String> {
    let preferences = PreferencesStore::new(storage, None)
        .read_checked()
        .map_err(|error| error.to_string())?;
    Ok(if preferences.learning_history_enabled {
        RecordingPreference::Enabled
    } else {
        RecordingPreference::Disabled
    })
}

pub fn capture_incremental_rounds(
    storage: &Storage,
    session: &mut PracticeSession,
    previous_current: usize,
) -> Result<(), PracticeSessionError> {
    if recording_preference(storage).map_err(PracticeSessionError::Storage)?
        == RecordingPreference::Disabled
    {
        return Ok(());
    }
    session.capture_incremental_rounds(previous_current, |timestamp| {
        LearningClock::capture(timestamp)
            .map_err(|error| PracticeSessionError::Storage(error.to_string()))
    })
}
