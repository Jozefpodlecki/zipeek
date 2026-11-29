use crate::services::performance_clock::PerformanceClock;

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

#[cfg(test)]
mod tests {
    use super::ClickSuppression;

    #[test]
    fn starts_without_suppression() {
        assert_eq!(ClickSuppression::default().until_ms, 0.0);
    }

    #[test]
    fn clearing_resets_the_deadline() {
        let mut guard = ClickSuppression { until_ms: 1200.0 };
        guard.clear();
        assert_eq!(guard.until_ms, 0.0);
    }
}
