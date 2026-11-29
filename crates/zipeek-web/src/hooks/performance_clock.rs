use yew::hook;

use crate::{hooks::use_app_environment, services::performance_clock::PerformanceClock};

#[hook]
pub(crate) fn use_performance_clock() -> PerformanceClock {
    use_app_environment().performance_clock
}
