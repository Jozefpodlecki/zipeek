use crate::settings::preferences::PreferencesService;
use yew::prelude::*;

#[hook]
pub fn use_preferences_service() -> PreferencesService {
    use_context::<PreferencesService>().expect("Application preferences provider is required")
}
