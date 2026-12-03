use yew::prelude::*;

use crate::app::hooks::use_app_environment;
use super::preferences::PreferencesService;

#[hook]
pub fn use_preferences() -> PreferencesService {
    use_app_environment().preferences
}
