use tokio::sync::watch;
use zipeek_db::refinement::{WorkerEvent, WorkerPhase, WorkerStatus};

#[derive(Default)]
pub struct Control {
    pub status: WorkerStatus,
    pub cancel: Option<watch::Sender<bool>>,
    pub closing: bool,
}

impl Control {
    pub fn active(&self) -> bool {
        matches!(self.status.phase, WorkerPhase::Starting | WorkerPhase::Running | WorkerPhase::Stopping)
    }

    pub fn request_stop(&mut self) {
        if self.active() {
            self.status.phase = WorkerPhase::Stopping;
            if let Some(cancel) = &self.cancel { cancel.send_replace(true); }
        }
    }

    pub fn event(&mut self, stage: &str, detail: String) {
        self.status.stage = Some(stage.into());
        self.status.events.push(WorkerEvent { stage: stage.into(), detail: detail.chars().take(2048).collect() });
        if self.status.events.len() > 32 { self.status.events.remove(0); }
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
    }

    #[test]
    fn event_history_is_bounded() {
        let mut control = Control::default();
        for index in 0..40 { control.event("lookup", index.to_string()); }
        assert_eq!(control.status.events.len(), 32);
        assert_eq!(control.status.events[0].detail, "8");
    }
}
