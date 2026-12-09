mod target;
pub use target::{LearningTargetContext, LearningTargetProvider, TargetSelector, TargetState};
mod analysis;
mod charts;
mod dashboard;
mod learning_history;
mod learning_time;
mod progress_reset;

pub use dashboard::{LearningSummary, LearningSummaryError, StatsPage};
pub use learning_history::{LearningHistoryError, LearningHistoryRepository};
pub use learning_time::{LearningClock, LearningTimeError};
pub use progress_reset::wipe_progress;

pub use analysis::{
    AnalysisError, AnalysisState, PedagogyAnalysisProvider, current_analysis, use_pedagogy_analysis, use_material_progress,
};
