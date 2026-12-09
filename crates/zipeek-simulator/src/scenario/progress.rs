#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AdvanceOptions {
    pub operation_budget: usize,
}

impl Default for AdvanceOptions {
    fn default() -> Self {
        Self {
            operation_budget: 24,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AdvanceReport {
    pub processed: usize,
    pub completed_work: usize,
    pub total_work: usize,
    pub finished: bool,
}

impl AdvanceReport {
    pub fn percentage(self, allocation: usize) -> usize {
        self.completed_work.saturating_mul(allocation) / self.total_work.max(1)
    }
}
