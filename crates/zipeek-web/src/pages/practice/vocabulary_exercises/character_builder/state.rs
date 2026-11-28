#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum BuilderPhase {
    #[default]
    Editing,
    RetryDelay,
    Reviewed {
        correct: bool,
    },
    Leaving {
        correct: bool,
    },
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct BuilderState {
    pub selection: Vec<usize>,
    pub phase: BuilderPhase,
    pub attempts: u32,
    pub mistakes: u32,
    pub retry_notice: bool,
}

impl BuilderState {
    pub fn reviewed(&self) -> bool {
        matches!(
            self.phase,
            BuilderPhase::Reviewed { .. } | BuilderPhase::Leaving { .. }
        )
    }

    pub fn editable(&self) -> bool {
        self.phase == BuilderPhase::Editing
    }
}
