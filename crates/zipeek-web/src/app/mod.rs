mod bootstrap;
mod environment;
mod error_page;
mod not_found;
mod query_params;
mod reset;
#[cfg(all(not(debug_assertions), not(feature = "release-e2e")))]
mod release_deterrent;
mod root;
mod route_placeholder;
mod routing;
mod search_context;
mod shell;
mod stage_transition;
mod startup;
mod storage_lifecycle;

pub use startup::run;

pub use query_params::use_query_params;
pub use reset::request as request_app_reset;
pub use routing::{GameId, Route, use_required_navigator};
pub use shell::navigation::{DrawerDestination, drawer_item_is_required, ordered_drawer_items};
pub use shell::themed_background::ThemedBackground;
pub use stage_transition::{
    AnimationHandle, AppStageTransition, StageAnimation, StageAnimator, StageEntrance,
};
