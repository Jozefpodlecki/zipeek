mod learning;
pub use learning::{EvidenceSubmission, HskPreferences, ReviewFocus};
mod appearance;
mod discovery;
mod error;
pub use error::PreferenceError;
mod model;
mod mutation;
pub use discovery::{DiscoveryMode, DiscoveryPreferences};
pub use mutation::{
    PreferenceChange, PreferenceCommit, PreferenceSnapshot, apply_preference_changes,
    preference_changes,
};
mod discovery_scene;
pub use discovery_scene::DiscoveryScene;
mod illustrations;
pub use illustrations::IllustrationPreferences;
mod navigation;
mod presentation;

pub use presentation::{
    LexicalFieldSetting, LexicalPresentationChange, LexicalPresentationField,
    LexicalPresentationProfile, PresentationDirection, PresentationLayout, PresentationPreferences,
};

pub use appearance::{ExerciseHanziSize, ExerciseHanziSpacing, HanziAnimationSpeed};
pub use model::Preferences;
pub use navigation::DrawerDestination;

pub const KEY: &str = "zipeek.preferences.v1";
pub const DEFAULT_GENERATION_RETRIES: u8 = 2;
pub const MAX_GENERATION_RETRIES: u8 = 5;

mod retention;
pub use retention::{HistoryRetention, HistoryRetentionAge};
