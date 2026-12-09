use yew::prelude::*;
use zipeek_browser::time::PerformanceClock;

#[hook]
pub fn use_performance_clock() -> PerformanceClock {
    use_context::<PerformanceClock>().expect("Application performance clock provider is required")
}
