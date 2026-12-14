use serde::Deserialize;

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct TargetProgress {
    pub total: usize,
    pub recognized: usize,
}

impl TargetProgress {
    pub fn percentage(&self) -> Option<f64> {
        (self.total > 0 && self.recognized <= self.total)
            .then(|| self.recognized as f64 * 100.0 / self.total as f64)
    }
}

#[derive(Clone, PartialEq)]
pub enum TargetState<E> {
    Unselected,
    Loading,
    Ready(TargetProgress),
    Failed(E),
}

#[cfg(test)]
mod tests {
    use super::TargetProgress;

    #[test]
    fn percentage_preserves_empty_and_invalid_counts() {
        for (total, recognized, expected) in [(0, 0, None), (0, 1, None), (4, 5, None), (4, 0, Some(0.0)), (4, 1, Some(25.0)), (4, 4, Some(100.0))] {
            assert_eq!(TargetProgress { total, recognized }.percentage(), expected);
        }
    }
}

