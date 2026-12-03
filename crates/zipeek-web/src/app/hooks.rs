use crate::app::environment::AppEnvironment;
use crate::platform::performance_clock::PerformanceClock;
use yew::prelude::*;
use yew_router::prelude::{Navigator, use_navigator};

#[hook]
pub fn use_app_environment() -> AppEnvironment {
    use_context::<AppEnvironment>().expect("AppEnvironment provider must wrap the application")
}

#[hook]
pub(crate) fn use_required_navigator() -> Navigator {
    use_navigator().expect("Routed component must be rendered inside a BrowserRouter")
}

#[hook]
pub(crate) fn use_performance_clock() -> PerformanceClock {
    use_app_environment().performance_clock
}
