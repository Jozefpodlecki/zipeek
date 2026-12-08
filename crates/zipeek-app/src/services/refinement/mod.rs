mod scheduler;
mod session;
mod state;
mod tools;

use std::{sync::{Arc, Condvar, Mutex}, thread};
use tokio::sync::watch;
use zipeek_db::refinement::{EnqueueResult, HistoryRequest, QueueStatus, RefinementError, RefinementHistory, RefinementRequest, RefinementStatus, WorkerConfig, WorkerPhase, WorkerStatus};

use crate::{database::NativeDatabase, services::{ai::{NativeAi, InferenceGate}, lexical_sources::NativeLexicalSources}};
use state::Control;

#[derive(Clone)]
pub struct NativeRefinement(Arc<Inner>);

struct Inner {
    database: NativeDatabase,
    sources: NativeLexicalSources,
    gate: Arc<InferenceGate>,
    control: Mutex<Control>,
    stopped: Condvar,
}

impl NativeRefinement {
    pub fn new(database: NativeDatabase, sources: NativeLexicalSources, gate: Arc<InferenceGate>) -> Self {
        Self(Arc::new(Inner {
            database, sources, gate,
            control: Mutex::new(Control::default()),
            stopped: Condvar::new(),
        }))
    }

    fn control(&self) -> std::sync::MutexGuard<'_, Control> {
        self.0.control.lock().unwrap_or_else(|error| error.into_inner())
    }

    pub fn start(&self, config: WorkerConfig) -> Result<WorkerStatus, RefinementError> {
        let mut control = self.control();
        if control.closing { return Err(RefinementError::Unavailable); }
        if control.active() { return Ok(control.status.clone()); }
        NativeAi::validate_refinement_endpoint(&config.endpoint).map_err(|error| RefinementError::Invalid(error.to_string()))?;
        if config.model.trim().is_empty() || config.model.len() > 256 || !(4096..=131072).contains(&config.context_tokens) || config.key.len() > 4096 {
            return Err(RefinementError::Invalid("Configure an AI model and a context window between 4096 and 131072 tokens".into()));
        }
        let (cancel, receiver) = watch::channel(false);
        control.status = WorkerStatus { phase: WorkerPhase::Starting, ..Default::default() };
        control.cancel = Some(cancel);
        let worker = self.clone();
        if let Err(error) = thread::Builder::new().name("zipeek-refinement".into()).spawn(move || {
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().map_err(|error| RefinementError::Database(error.to_string()))?;
                runtime.block_on(scheduler::run(&worker, config, receiver))
            })).unwrap_or_else(|_| Err(RefinementError::Database("Refinement worker panicked; interrupted claims will be recovered on restart".into())));
            let mut control = worker.control();
            control.cancel = None;
            control.status.phase = if result.is_ok() { WorkerPhase::Stopped } else { WorkerPhase::Failed };
            control.status.error = result.err().map(|error| error.to_string());
            control.status.target = None;
            control.status.headword = None;
            control.status.stage = None;
            worker.0.stopped.notify_all();
        }) {
            control.cancel = None;
            control.status.phase = WorkerPhase::Failed;
            control.status.error = Some(error.to_string());
            return Err(RefinementError::Database(error.to_string()));
        }
        Ok(control.status.clone())
    }

    pub fn stop(&self) -> WorkerStatus {
        let mut control = self.control();
        control.request_stop();
        control.status.clone()
    }

    pub fn begin_shutdown(&self) {
        let mut control = self.control();
        control.closing = true;
        control.request_stop();
    }

    pub fn wait_stopped(&self) {
        let _guard = self.0.stopped.wait_while(self.control(), |control| control.active()).unwrap_or_else(|error| error.into_inner());
    }

    pub async fn status(&self) -> RefinementStatus {
        let worker = self.control().status.clone();
        let queue = self.0.database.refinement(RefinementRequest::Status).await.and_then(decode::<QueueStatus>);
        match queue {
            Ok(queue) => RefinementStatus { worker, queue: Some(queue), queue_error: None },
            Err(error) => RefinementStatus { worker, queue: None, queue_error: Some(error.to_string()) },
        }
    }

    pub async fn enqueue(&self, entry_id: u32) -> Result<EnqueueResult, RefinementError> {
        if self.control().closing { return Err(RefinementError::Unavailable); }
        self.0.database.refinement(RefinementRequest::Prepare).await?;
        decode(self.0.database.refinement(RefinementRequest::Enqueue { entry_id, priority: 100 }).await?)
    }

    pub async fn history(&self, request: HistoryRequest) -> Result<RefinementHistory, RefinementError> {
        let status: QueueStatus = decode(self.0.database.refinement(RefinementRequest::Status).await?)?;
        if !status.available { return Err(RefinementError::Unavailable); }
        if !status.initialized { return Ok(RefinementHistory::default()); }
        decode(self.0.database.refinement(RefinementRequest::History { query: request.query, state: request.state, limit: request.limit }).await?)
    }

    fn event(&self, stage: &str, detail: impl Into<String>) {
        self.control().event(stage, detail.into());
    }
}

fn decode<T: serde::de::DeserializeOwned>(value: serde_json::Value) -> Result<T, RefinementError> {
    serde_json::from_value(value).map_err(|error| RefinementError::Database(error.to_string()))
}
