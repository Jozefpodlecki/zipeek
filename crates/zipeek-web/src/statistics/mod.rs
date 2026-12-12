mod target;
pub use target::{LearningTargetContext, LearningTargetProvider, TargetSelector, TargetState};
mod analysis;
mod charts;
mod dashboard;
mod progress_reset;

pub use dashboard::{LearningSummaryError, StatsPage, home_summary};
pub use progress_reset::wipe_progress;

pub use analysis::{
    AnalysisError, AnalysisState, PedagogyAnalysisProvider, current_analysis,
    use_material_progress, use_pedagogy_analysis,
};
