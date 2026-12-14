#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AnalysisMode {
    Disabled,
    Enabled,
    Paused,
    PreferenceFailed(String),
    Closed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnalysisRequest {
    Automatic,
    Manual,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnalysisAdmission {
    Ignored,
    Coalesced,
    Launch,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AnalysisRun {
    mode: AnalysisMode,
    generation: u64,
    revision: u64,
}

impl AnalysisRun {
    pub fn mode(&self) -> &AnalysisMode {
        &self.mode
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnalysisDisposition {
    Publish,
    Continue,
    Discard,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AnalysisCompletion {
    pub disposition: AnalysisDisposition,
    pub reset_worker: bool,
}

enum RunState {
    Idle,
    Scheduled,
    Running(AnalysisRun),
}

pub struct AnalysisSchedule {
    mode: AnalysisMode,
    generation: u64,
    requested: u64,
    state: RunState,
}

impl Default for AnalysisSchedule {
    fn default() -> Self {
        Self { mode: AnalysisMode::Closed, generation: 0, requested: 0, state: RunState::Idle }
    }
}

impl AnalysisSchedule {
    pub fn configure(&mut self, mode: AnalysisMode) -> bool {
        if self.mode == mode {
            return false;
        }
        self.mode = mode;
        self.generation = self.generation.wrapping_add(1);
        true
    }

    pub fn request(&mut self, request: AnalysisRequest) -> AnalysisAdmission {
        if self.mode != AnalysisMode::Enabled
            && !(request == AnalysisRequest::Manual && self.mode == AnalysisMode::Disabled)
        {
            return AnalysisAdmission::Ignored;
        }
        self.requested = self.requested.wrapping_add(1);
        if matches!(self.state, RunState::Idle) {
            self.state = RunState::Scheduled;
            AnalysisAdmission::Launch
        } else {
            AnalysisAdmission::Coalesced
        }
    }

    pub fn next_run(&mut self) -> Option<AnalysisRun> {
        if !matches!(self.state, RunState::Scheduled) {
            return None;
        }
        if !matches!(self.mode, AnalysisMode::Enabled | AnalysisMode::Disabled) {
            self.state = RunState::Idle;
            return None;
        }
        let run = AnalysisRun { mode: self.mode.clone(), generation: self.generation, revision: self.requested };
        self.state = RunState::Running(run.clone());
        Some(run)
    }

    pub fn is_current_analysis(&self, run: &AnalysisRun) -> bool {
        self.mode == AnalysisMode::Enabled && self.is_current(run) && self.is_active(run)
    }

    fn is_current(&self, run: &AnalysisRun) -> bool {
        self.mode == run.mode && self.generation == run.generation
    }

    fn is_active(&self, run: &AnalysisRun) -> bool {
        matches!(&self.state, RunState::Running(active) if active == run)
    }

    pub fn complete(&mut self, run: &AnalysisRun, failed: bool) -> AnalysisCompletion {
        if !self.is_active(run) {
            return AnalysisCompletion { disposition: AnalysisDisposition::Discard, reset_worker: false };
        }
        let current = self.is_current(run);
        let newer = self.requested != run.revision;
        let obsolete = !current || newer;
        let disposition = if obsolete && (self.mode == AnalysisMode::Enabled || (self.mode == AnalysisMode::Disabled && newer)) {
            AnalysisDisposition::Continue
        } else if obsolete {
            AnalysisDisposition::Discard
        } else {
            AnalysisDisposition::Publish
        };
        self.state = if disposition == AnalysisDisposition::Continue {
            RunState::Scheduled
        } else {
            RunState::Idle
        };
        AnalysisCompletion { disposition, reset_worker: current && failed }
    }
}

#[cfg(test)]
mod tests {
    use super::{AnalysisAdmission, AnalysisDisposition, AnalysisMode, AnalysisRequest, AnalysisSchedule};

    #[test]
    fn disabled_mode_allows_only_manual_health_checks() {
        let mut schedule = AnalysisSchedule::default();
        schedule.configure(AnalysisMode::Disabled);
        assert_eq!(schedule.request(AnalysisRequest::Automatic), AnalysisAdmission::Ignored);
        assert_eq!(schedule.request(AnalysisRequest::Manual), AnalysisAdmission::Launch);
        let run = schedule.next_run().unwrap();
        assert_eq!(run.mode(), &AnalysisMode::Disabled);
        assert!(!schedule.is_current_analysis(&run));
        assert_eq!(schedule.complete(&run, false).disposition, AnalysisDisposition::Publish);
        assert!(schedule.next_run().is_none());
    }

    #[test]
    fn requests_coalesce_without_publishing_obsolete_results() {
        let mut schedule = AnalysisSchedule::default();
        schedule.configure(AnalysisMode::Enabled);
        assert_eq!(schedule.request(AnalysisRequest::Automatic), AnalysisAdmission::Launch);
        let first = schedule.next_run().unwrap();
        assert_eq!(schedule.request(AnalysisRequest::Manual), AnalysisAdmission::Coalesced);
        assert!(schedule.is_current_analysis(&first));
        assert_eq!(schedule.complete(&first, false).disposition, AnalysisDisposition::Continue);
        let next = schedule.next_run().unwrap();
        assert_ne!(first, next);
        assert!(schedule.next_run().is_none());
        let duplicate = schedule.complete(&first, true);
        assert_eq!(duplicate.disposition, AnalysisDisposition::Discard);
        assert!(!duplicate.reset_worker);
        assert!(schedule.is_current_analysis(&next));
        let completion = schedule.complete(&next, true);
        assert_eq!(completion.disposition, AnalysisDisposition::Publish);
        assert!(completion.reset_worker);
    }

    #[test]
    fn pausing_invalidates_analysis_and_old_failures_cannot_reset_new_worker() {
        let mut schedule = AnalysisSchedule::default();
        schedule.configure(AnalysisMode::Enabled);
        schedule.request(AnalysisRequest::Automatic);
        let first = schedule.next_run().unwrap();
        schedule.configure(AnalysisMode::Paused);
        assert!(!schedule.is_current_analysis(&first));
        assert_eq!(schedule.request(AnalysisRequest::Automatic), AnalysisAdmission::Ignored);
        schedule.configure(AnalysisMode::Enabled);
        assert_eq!(schedule.request(AnalysisRequest::Automatic), AnalysisAdmission::Coalesced);
        let completion = schedule.complete(&first, true);
        assert_eq!(completion.disposition, AnalysisDisposition::Continue);
        assert!(!completion.reset_worker);
        let next = schedule.next_run().unwrap();
        assert!(schedule.is_current_analysis(&next));
        schedule.configure(AnalysisMode::Closed);
        assert_eq!(schedule.complete(&next, false).disposition, AnalysisDisposition::Discard);
        assert!(schedule.next_run().is_none());
    }
}
