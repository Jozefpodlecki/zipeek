use web_sys::Performance;
use yew::prelude::*;

#[derive(Clone, Debug, PartialEq)]
pub struct PerformanceClock(Performance);

impl PerformanceClock {
    pub fn new(performance: Performance) -> Self {
        Self(performance)
    }

    pub fn now_ms(&self) -> f64 {
        self.0.now()
    }
}

#[hook]
pub fn use_performance_clock() -> PerformanceClock {
    use_context::<PerformanceClock>().expect("Application performance clock provider is required")
}
