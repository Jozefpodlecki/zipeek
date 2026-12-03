use crate::platform::performance_clock::PerformanceClock;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct ClickSuppression {
    until_ms: f64,
}

impl ClickSuppression {
    const DURATION_MS: f64 = 350.0;

    pub fn is_active(&self, clock: &PerformanceClock) -> bool {
        clock.now_ms() < self.until_ms
    }

    pub fn start(&mut self, clock: &PerformanceClock) {
        self.until_ms = clock.now_ms() + Self::DURATION_MS;
    }

    pub fn clear(&mut self) {
        self.until_ms = 0.0;
    }
}

