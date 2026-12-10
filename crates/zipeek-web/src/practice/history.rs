use web_sys::Storage;
use zipeek_application::practice::session::RecordingPreference;

use crate::settings::PreferencesStore;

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
