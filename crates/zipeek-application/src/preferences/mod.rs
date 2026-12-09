mod learning;
pub use learning::{EvidenceSubmission, HskPreferences, ReviewFocus};
mod appearance;
mod model;
mod navigation;

pub use appearance::{ExerciseHanziSize, ExerciseHanziSpacing, HanziAnimationSpeed};
pub use model::Preferences;
pub use navigation::DrawerDestination;

pub const KEY: &str = "zipeek.preferences.v1";
