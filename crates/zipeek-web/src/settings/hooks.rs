use crate::settings::preferences::PreferencesService;
use yew::prelude::*;
use zipeek_application::preferences::Preferences;

#[hook]
pub fn use_preferences_service() -> PreferencesService {
    use_context::<PreferencesService>().expect("Application preferences provider is required")
}

#[hook]
pub fn use_preferences() -> Preferences {
    use_context::<Preferences>().expect("Application preferences snapshot provider is required")
}
