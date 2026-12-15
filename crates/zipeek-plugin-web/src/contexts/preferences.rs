use yew::prelude::*;
use zipeek_services::preferences::PreferencesStore;

#[hook]
pub fn use_preferences_store() -> PreferencesStore {
    use_context::<PreferencesStore>().expect("Application preferences store provider is required")
}
