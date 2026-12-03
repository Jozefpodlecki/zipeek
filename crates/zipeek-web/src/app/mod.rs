mod bootstrap;
mod environment;
mod error_page;
mod not_found;
mod query_params;
mod reset;
mod root;
mod route_placeholder;
mod routing;
mod search_context;
mod shell;
mod stage_transition;
mod startup;

pub use startup::run;

pub(crate) use query_params::use_query_params;
pub(crate) use reset::request as request_app_reset;
pub(crate) use routing::{GameId, Route, use_required_navigator};
pub(crate) use shell::navigation::{NAVIGATION_ITEMS, drawer_item_is_required};
pub(crate) use shell::themed_background::ThemedBackground;
pub(crate) use stage_transition::{AnimationHandle, AppStageTransition, StageAnimation, StageAnimator, StageEntrance};
