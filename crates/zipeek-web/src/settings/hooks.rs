use yew::prelude::*;

#[hook]
pub(crate) fn use_preferences_service() -> crate::settings::preferences::PreferencesService {
    use_context::<crate::settings::preferences::PreferencesService>().expect("Application preferences provider is required")
}
