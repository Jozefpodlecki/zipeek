mod appearance;
mod browse;
mod database;
mod navigator;
mod performance_clock;
mod exclusions;
mod practice_sessions;
mod service_management;
mod speech;
mod theme;
mod word_sets;
mod query_params;

use crate::AppEnvironment;
pub(crate) use appearance::use_appearance;
pub(crate) use browse::use_browse;
pub use database::{use_database_commands, use_database_status, use_dictionary, use_word_query_service};
pub(crate) use exclusions::{SavedExclusions, use_saved_exclusions};
pub(crate) use navigator::use_required_navigator;
pub(crate) use performance_clock::use_performance_clock;
pub(crate) use practice_sessions::{use_practice_session_inventory, use_practice_session_store};
pub use service_management::{use_ai_service, use_image_service, use_speech_service};
pub use speech::{use_stt_service, use_tts_service};
pub use theme::{use_theme, use_theme_commands};
pub(crate) use word_sets::use_word_sets;

use yew::prelude::*;

#[hook]
pub fn use_app_environment() -> AppEnvironment {
    use_context::<AppEnvironment>().expect("AppEnvironment provider must wrap the application")
}

pub(crate) use query_params::use_query_params;
