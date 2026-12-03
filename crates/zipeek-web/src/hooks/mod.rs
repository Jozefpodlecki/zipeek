mod appearance;
mod browse;
mod database;
mod exclusions;
mod practice_sessions;
mod service_management;
mod speech;
mod theme;
mod word_sets;
mod query_params;

use crate::{AppEnvironment, services::{performance_clock::PerformanceClock, practice_profiles::PracticeProfilesStore}};
use yew_router::prelude::{Navigator, use_navigator};
pub(crate) use appearance::use_appearance;
pub(crate) use browse::use_browse;
pub use database::{use_database_commands, use_database_status, use_dictionary, use_word_query_service};
pub(crate) use database::use_database_debug_service;
pub(crate) use exclusions::{SavedExclusions, use_saved_exclusions};
pub(crate) use practice_sessions::{use_practice_session_inventory, use_practice_session_store};
pub use service_management::{use_ai_service, use_image_service, use_local_speech_status};
pub use speech::{use_stt_service, use_tts_service};
pub use theme::{use_theme, use_theme_commands};
pub(crate) use word_sets::use_word_sets;

use yew::prelude::*;

#[hook]
pub fn use_app_environment() -> AppEnvironment {
    use_context::<AppEnvironment>().expect("AppEnvironment provider must wrap the application")
}

pub(crate) use query_params::use_query_params;

#[hook]
pub(crate) fn use_required_navigator() -> Navigator {
    use_navigator().expect("Routed component must be rendered inside a BrowserRouter")
}

#[hook]
pub(crate) fn use_performance_clock() -> PerformanceClock {
    use_app_environment().performance_clock
}

#[hook]
pub(crate) fn use_practice_profiles_store() -> PracticeProfilesStore {
    use_app_environment().practice_profiles
}

mod grammar;
pub(crate) use grammar::use_grammar_catalogue;

mod scroller;
pub use scroller::{Scroller, use_scroller};

mod documents;
pub use documents::use_document_service;
