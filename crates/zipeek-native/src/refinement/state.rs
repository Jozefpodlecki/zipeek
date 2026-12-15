use std::time::{Instant, SystemTime, UNIX_EPOCH};
use tokio::sync::watch;
use tracing::{error, info, warn};
use zipeek_db::refinement::{ExecutionPhaseTiming, WorkerEvent, WorkerPhase, WorkerStatus};

pub async fn cancelled(receiver: &mut watch::Receiver<bool>) {
    if *receiver.borrow() {
        return;
    }
    let _ = receiver.wait_for(|value| *value).await;
}

pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| {
            duration.as_millis().min(u64::MAX as u128) as u64
        })
}

#[derive(Default)]
pub struct Control {
    execution_phase_clock: Option<(String, Instant)>,
    pub status: WorkerStatus,
    pub cancel: Option<watch::Sender<bool>>,
    pub closing: bool,
}

impl Control {
    pub fn reset_timing(&mut self) {
        self.execution_phase_clock = None;
    }
    pub fn active(&self) -> bool {
        matches!(
            self.status.phase,
            WorkerPhase::Starting | WorkerPhase::Running | WorkerPhase::Stopping
        )
    }

    pub fn request_stop(&mut self) {
        if self.active() && self.status.phase != WorkerPhase::Stopping {
            self.status.phase = WorkerPhase::Stopping;
            self.event(
                "stopping",
                "Cancellation requested; settling current work".into(),
            );
            if let Some(cancel) = &self.cancel {
                cancel.send_replace(true);
            }
        }
    }

    pub fn finish(&mut self, error: Option<String>) {
        self.cancel = None;
        self.status.phase = if error.is_some() {
            WorkerPhase::Failed
        } else {
            WorkerPhase::Stopped
        };
        self.status.execution_started_at_ms = None;
        self.status.target = None;
        self.status.capability = None;
        self.status.headword = None;
        self.status.attempt = None;
        self.status.attempt_started_at_ms = None;
        self.status.attempt_tool_calls = 0;
        self.status.ended_at_ms = Some(now_ms());
        self.status.error = error;
        if let Some(error) = self.status.error.clone() {
            self.event("failed", error);
        } else {
            self.event("stopped", "Worker exited".into());
        }
    }

    pub fn tool_called(&mut self) {
        self.status.tool_calls = self.status.tool_calls.saturating_add(1);
        self.status.attempt_tool_calls = self.status.attempt_tool_calls.saturating_add(1);
    }

    pub fn set_execution_phase(&mut self, phase: &str) {
        if self
            .execution_phase_clock
            .as_ref()
            .is_none_or(|(previous, _)| previous != phase)
        {
            if let Some((previous, started)) = self.execution_phase_clock.take() {
                let elapsed_ms = started.elapsed().as_millis().min(u64::MAX as u128) as u64;
                info!(stage = %previous, elapsed_ms, target_id = ?self.status.target, event = "refinement_execution_phase_timing");
                self.status.execution_phase_timings.push(ExecutionPhaseTiming {
                    phase: previous,
                    elapsed_ms,
                });
                if self.status.execution_phase_timings.len() > 128 {
                    self.status.execution_phase_timings.remove(0);
                }
            }
            self.execution_phase_clock = Some((phase.into(), Instant::now()));
            self.status.execution_phase_started_at_ms = Some(now_ms());
        }
        self.status.execution_phase = Some(phase.into());
    }

    pub fn event(&mut self, stage: &str, detail: String) {
        self.set_execution_phase(stage);
        let detail: String = detail.chars().take(2048).collect();
        if self
            .status
            .events
            .last()
            .is_some_and(|event| event.stage == stage && event.detail == detail)
        {
            return;
        }
        if stage == "failed" {
            error!(stage, target_id = ?self.status.target, event = "refinement_worker_failed");
        } else if matches!(
            stage,
            "retry_scheduled" | "index_unavailable" | "kaikki_unavailable" | "source_unavailable"
        ) {
            warn!(stage, target_id = ?self.status.target, event = "refinement_execution_phase");
        } else if stage != "idle" {
            info!(stage, target_id = ?self.status.target, event = "refinement_execution_phase");
        }
        self.status.events.push(WorkerEvent {
            timestamp_ms: now_ms(),
            stage: stage.into(),
            detail,
        });
        if self.status.events.len() > 32 {
            self.status.events.remove(0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stop_is_idempotent_and_signals_active_worker() {
        let mut control = Control::default();
        control.request_stop();
        assert_eq!(control.status.phase, WorkerPhase::Stopped);
        let (sender, receiver) = watch::channel(false);
        control.cancel = Some(sender);
        control.status.phase = WorkerPhase::Starting;
        control.request_stop();
        control.request_stop();
        assert_eq!(control.status.phase, WorkerPhase::Stopping);
        assert!(*receiver.borrow());
        assert!(control.active());
        assert_eq!(control.status.events.len(), 1);
    }

    #[test]
    fn direct_phase_transitions_update_timing_without_duplicate_events() {
        let mut control = Control::default();
        control.event("claimed", "entry:1".into());
        control.set_execution_phase("reasoning");
        let started = control.status.execution_phase_started_at_ms;
        control.set_execution_phase("reasoning");
        assert_eq!(control.status.execution_phase_started_at_ms, started);
        assert_eq!(control.status.events.len(), 1);
        assert_eq!(control.status.execution_phase_timings.len(), 1);
        assert_eq!(control.status.execution_phase_timings[0].phase, "claimed");
        control.set_execution_phase("settling");
        assert_eq!(control.status.execution_phase.as_deref(), Some("settling"));
        assert_eq!(control.status.execution_phase_timings[1].phase, "reasoning");
    }

    #[test]
    fn repeated_idle_events_do_not_evict_history() {
        let mut control = Control::default();
        control.event("completed", "entry:1".into());
        for _ in 0..40 {
            control.event("idle", "No eligible job currently ready".into());
        }
        assert_eq!(control.status.events.len(), 2);
        assert_eq!(control.status.execution_phase.as_deref(), Some("idle"));
        assert_ne!(control.status.events[1].timestamp_ms, 0);
    }

    #[test]
    fn terminal_failure_preserves_reason_and_clears_active_claim() {
        let mut control = Control::default();
        control.status.phase = WorkerPhase::Running;
        control.status.target = Some("entry:1".into());
        control.status.headword = Some("词".into());
        control.finish(Some("AI request failed".into()));
        assert!(!control.active());
        assert_eq!(control.status.phase, WorkerPhase::Failed);
        assert_eq!(control.status.error.as_deref(), Some("AI request failed"));
        assert!(control.status.ended_at_ms.is_some());
        assert!(control.status.target.is_none());
        assert!(control.status.headword.is_none());
        assert_eq!(
            control
                .status
                .events
                .last()
                .map(|event| event.stage.as_str()),
            Some("failed")
        );
    }

    #[test]
    fn successful_stop_records_terminal_event() {
        let mut control = Control::default();
        control.status.phase = WorkerPhase::Stopping;
        control.finish(None);
        assert_eq!(control.status.phase, WorkerPhase::Stopped);
        assert!(control.status.error.is_none());
        assert!(control.status.ended_at_ms.is_some());
        assert_eq!(
            control
                .status
                .events
                .last()
                .map(|event| event.stage.as_str()),
            Some("stopped")
        );
    }

    #[test]
    fn event_history_is_bounded() {
        let mut control = Control::default();
        for index in 0..40 {
            control.event("lookup", index.to_string());
        }
        assert_eq!(control.status.events.len(), 32);
        assert_eq!(control.status.events[0].detail, "8");
    }
}
