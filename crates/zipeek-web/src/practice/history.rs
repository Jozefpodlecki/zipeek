use zipeek_application::practice::session::RecordingPreference;

use zipeek_services::preferences::PreferencesStore;

pub fn recording_preference(store: &PreferencesStore) -> Result<RecordingPreference, String> {
    let preferences = store.read_checked().map_err(|error| error.to_string())?;
    Ok(if preferences.learning_history_enabled {
        RecordingPreference::Enabled
    } else {
        RecordingPreference::Disabled
    })
}
