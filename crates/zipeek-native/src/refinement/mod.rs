use std::panic;
use std::panic::AssertUnwindSafe;
use std::path::PathBuf;
use std::sync::MutexGuard;
use tokio::runtime::Builder;
mod capability;
mod observer;
mod scheduler;
mod schema;
mod session;
mod state;
mod tools;

use std::{
    sync::{Arc, Condvar, Mutex},
    thread,
};
use tokio::{runtime::Handle, sync::watch};
use zipeek_db::refinement::{
    EnqueueResult, HistoryRequest, MAX_REFINEMENT_DEADLINE_SECONDS,
    MIN_REFINEMENT_DEADLINE_SECONDS, RefinementError, RefinementHistory, RefinementStatus,
    RefinementCapability, CapabilityRunStatus, WorkerConfig, WorkerPhase, WorkerStatus,
};

use crate::services::ai::{InferenceGate, NativeAi};
use crate::{database::NativeDatabase, lexical_sources::NativeLexicalSources};
use state::Control;

#[derive(Clone, Default)]
pub struct RunOptions {
    pub limit: Option<u32>,
    pub entry_id: Option<u32>,
    pub reasoning: Option<bool>,
    pub capture_directory: Option<PathBuf>,
}

#[derive(Clone)]
pub struct NativeRefinement(Arc<Inner>);

struct Inner {
    database: NativeDatabase,
    sources: NativeLexicalSources,
    gate: Arc<InferenceGate>,
    indexing_runtime: Handle,
    control: Mutex<Control>,
    stopped: Condvar,
}

impl NativeRefinement {
    pub fn new(
        database: NativeDatabase,
        sources: NativeLexicalSources,
        gate: Arc<InferenceGate>,
        indexing_runtime: Handle,
    ) -> Self {
        Self(Arc::new(Inner {
            database,
            sources,
            gate,
            indexing_runtime,
            control: Mutex::new(Control::default()),
            stopped: Condvar::new(),
        }))
    }

    fn control(&self) -> MutexGuard<'_, Control> {
        self.0
            .control
            .lock()
            .unwrap_or_else(|error| error.into_inner())
    }

    pub fn start(&self, config: WorkerConfig) -> Result<WorkerStatus, RefinementError> {
        self.start_with_options(config, RunOptions::default())
    }

    pub fn start_with_options(
        &self,
        config: WorkerConfig,
        options: RunOptions,
    ) -> Result<WorkerStatus, RefinementError> {
        if !RefinementCapability::valid_selection(&config.enabled_capabilities) {
            return Err(RefinementError::Invalid(
                "Select at least one implemented refinement capability without duplicates".into(),
            ));
        }
        if options.limit == Some(0) {
            return Err(RefinementError::Invalid(
                "Item limit must be positive".into(),
            ));
        }
        let mut control = self.control();
        if control.closing {
            return Err(RefinementError::Unavailable);
        }
        if control.active() {
            return Ok(control.status.clone());
        }
        NativeAi::validate_refinement_endpoint(&config.endpoint, &config.key)
            .map_err(|error| RefinementError::Invalid(error.to_string()))?;
        if config.model.trim().is_empty()
            || config.model.len() > 256
            || !(4096..=131072).contains(&config.context_tokens)
        {
            return Err(RefinementError::Invalid(
                "Configure an AI model and a context window between 4096 and 131072 tokens".into(),
            ));
        }
        if !(MIN_REFINEMENT_DEADLINE_SECONDS..=MAX_REFINEMENT_DEADLINE_SECONDS)
            .contains(&config.deadline_seconds)
        {
            return Err(RefinementError::Invalid(
                "AI execution deadline must be between 60 and 1800 seconds".into(),
            ));
        }
        let (cancel, receiver) = watch::channel(false);
        control.status = WorkerStatus {
            phase: WorkerPhase::Starting,
            capability_runs: config.enabled_capabilities.iter().copied().map(CapabilityRunStatus::new).collect(),
            model: Some(config.model.clone()),
            context_tokens: Some(config.context_tokens),
            deadline_seconds: Some(config.deadline_seconds),
            started_at_ms: Some(state::now_ms()),
            ..Default::default()
        };
        control.cancel = Some(cancel);
        control.reset_timing();
        control.event("starting", "Worker accepted start request".into());
        let worker = self.clone();
        if let Err(error) = thread::Builder::new().name("zipeek-refinement".into()).spawn(move || {
            let result = panic::catch_unwind(AssertUnwindSafe(|| {
                let runtime = Builder::new_current_thread().enable_all().build().map_err(|error| RefinementError::Database(error.to_string()))?;
                runtime.block_on(scheduler::run(&worker, config, options, receiver))
            })).unwrap_or_else(|_| Err(RefinementError::Database("Refinement worker panicked; interrupted claims will be recovered on restart".into())));
            let mut control = worker.control();
            control.finish(result.err().map(|error| error.to_string()));
            worker.0.stopped.notify_all();
        }) {
            control.finish(Some(error.to_string()));
            self.0.stopped.notify_all();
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

    pub fn allow_starts(&self) {
        self.control().closing = false;
    }

    pub fn wait_stopped(&self) {
        let _guard = self
            .0
            .stopped
            .wait_while(self.control(), |control| control.active())
            .unwrap_or_else(|error| error.into_inner());
    }

    pub fn worker_status(&self) -> WorkerStatus {
        self.control().status.clone()
    }

    pub async fn status(&self) -> RefinementStatus {
        let queue = self.0.database.refinement_queue().await;
        let worker = self.control().status.clone();
        match queue {
            Ok(queue) => RefinementStatus {
                worker,
                queue: Some(queue),
                queue_error: None,
            },
            Err(error) => RefinementStatus {
                worker,
                queue: None,
                queue_error: Some(error.to_string()),
            },
        }
    }

    pub async fn enqueue(&self, entry_id: u32) -> Result<EnqueueResult, RefinementError> {
        if self.control().closing {
            return Err(RefinementError::Unavailable);
        }
        self.0.database.enqueue_refinement(entry_id, 100).await
    }

    pub async fn history(
        &self,
        request: HistoryRequest,
    ) -> Result<RefinementHistory, RefinementError> {
        self.0.database.refinement_history(request).await
    }

    fn event(&self, stage: &str, detail: impl Into<String>) {
        self.control().event(stage, detail.into());
    }
}
