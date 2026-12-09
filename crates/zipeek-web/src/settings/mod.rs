mod hooks;
mod hsk_preferences_selector;
mod page;
mod personal_storage;
mod preferences;
mod widget;

pub use hooks::use_preferences_service;

pub use hsk_preferences_selector::HskPreferencesSelector;
pub use page::SettingsPage;
pub use preferences::{
    EvidenceSubmission, ExerciseTypography, HanziAnimationSpeed, HskPreferences,
    KEY as PREFERENCES_KEY, PreferencesService, PreferencesStore,
};
