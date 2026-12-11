mod learning;
pub use learning::{EvidenceSubmission, HskPreferences, ReviewFocus};
mod appearance;
mod model;
mod discovery;
pub use discovery::{DiscoveryMode, DiscoveryPreferences};
mod discovery_scene;
pub use discovery_scene::DiscoveryScene;
mod illustrations;
pub use illustrations::IllustrationPreferences;
mod navigation;

pub use appearance::{ExerciseHanziSize, ExerciseHanziSpacing, HanziAnimationSpeed};
pub use model::Preferences;
pub use navigation::DrawerDestination;

pub const KEY: &str = "zipeek.preferences.v1";
