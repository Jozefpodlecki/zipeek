use std::{cell::RefCell, rc::Rc};

use chrono::Utc;
use wasm_bindgen_futures::spawn_local;
use web_sys::{Document, Window};
use yew::Callback;
use zipeek_browser::pedagogy_worker::PedagogyWorker;
use zipeek_db::wasm::{BrowserLockService, LockManager};
use zipeek_pedagogy::worker_wire::{WorkerCommand, WorkerOutput};

use super::{
    AnalysisError, AnalysisResult, AnalysisState,
    evidence::{analysis_from_manifest, checkpoints, committed_batch, manifest, pending_batches},
};
use crate::statistics::LearningHistoryRepository;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AnalysisMode {
    Disabled,
    Enabled,
    Paused,
    PreferenceFailed(String),
    Closed,
}

struct Control {
    mode: AnalysisMode,
    generation: u64,
    requested: u64,
    running: bool,
    worker: Option<PedagogyWorker>,
}

pub struct AnalysisCoordinator {
    repository: LearningHistoryRepository,
    materials: crate::courses::MaterialRepository,
    personal: zipeek_services::database::DatabaseService,
    window: Window,
    document: Document,
    publish: Callback<AnalysisState>,
    control: RefCell<Control>,
}

impl AnalysisCoordinator {
    pub fn new(
        repository: LearningHistoryRepository,
        materials: crate::courses::MaterialRepository,
        personal: zipeek_services::database::DatabaseService,
        window: Window,
        document: Document,
        publish: Callback<AnalysisState>,
    ) -> Self {
        Self {
            repository,
            materials,
            personal,
            window,
            document,
            publish,
            control: RefCell::new(Control {
                mode: AnalysisMode::Closed,
                generation: 0,
                requested: 0,
                running: false,
                worker: None,
            }),
        }
    }

    pub fn configure(self: &Rc<Self>, mode: AnalysisMode) {
        let old_worker = {
            let mut control = self.control.borrow_mut();
            if control.mode == mode {
                return;
            }
            control.mode = mode.clone();
            control.generation = control.generation.wrapping_add(1);
            control.worker.take()
        };
        if let Some(worker) = old_worker {
            worker.close();
        }
        match mode {
            AnalysisMode::Enabled => self.request(),
            AnalysisMode::Disabled => self.publish.emit(AnalysisState::Disabled),
            AnalysisMode::Paused => self.publish.emit(AnalysisState::Paused),
            AnalysisMode::PreferenceFailed(error) => {
                self.publish
                    .emit(AnalysisState::Failed(Rc::new(AnalysisError::Preference(
                        error,
                    ))))
            }
            AnalysisMode::Closed => {}
        }
    }

    pub fn request(self: &Rc<Self>) {
        self.schedule(false);
    }

    pub fn refresh(self: &Rc<Self>) {
        self.schedule(true);
    }

    fn schedule(self: &Rc<Self>, manual: bool) {
        let launch = {
            let mut control = self.control.borrow_mut();
            if control.mode != AnalysisMode::Enabled
                && !(manual && control.mode == AnalysisMode::Disabled)
            {
                return;
            }
            control.requested = control.requested.wrapping_add(1);
            if control.running {
                false
            } else {
                control.running = true;
                true
            }
        };
        if launch {
            let coordinator = self.clone();
            spawn_local(async move { coordinator.run().await });
        }
    }

    fn current(&self, generation: u64) -> bool {
        let control = self.control.borrow();
        control.mode == AnalysisMode::Enabled && control.generation == generation
    }

    fn require_current(&self, generation: u64) -> Result<(), AnalysisError> {
        if self.current(generation) {
            Ok(())
        } else {
            Err(AnalysisError::Cancelled)
        }
    }

    fn worker(&self) -> Result<PedagogyWorker, AnalysisError> {
        let mut control = self.control.borrow_mut();
        if let Some(worker) = &control.worker {
            if !worker.is_closed() {
                return Ok(worker.clone());
            }
        }
        let worker = PedagogyWorker::new(&self.window, &self.document)?;
        control.worker = Some(worker.clone());
        Ok(worker)
    }

    async fn analyze(&self, generation: u64) -> Result<AnalysisResult, AnalysisError> {
        self.require_current(generation)?;
        // Recognition awards are persisted during recording. Refresh their
        // derived material projection through the storage coordinator, not
        // by opening a second database inside the pedagogical worker.
        if let Err(error) = self.materials.refresh_progress(&self.personal).await {
            log::warn!("Material progress projection failed: {error}");
        }
        self.require_current(generation)?;
        for _ in 0..3 {
            self.require_current(generation)?;
            let entries = manifest(&self.repository).await?;
            self.require_current(generation)?;
            let batches = pending_batches(&entries);
            if batches.is_empty() {
                return analysis_from_manifest(entries);
            }
            let worker = self.worker()?;
            for revisions in batches {
                self.require_current(generation)?;
                let items = match committed_batch(&self.repository, &revisions).await {
                    Ok(items) => items,
                    Err(AnalysisError::EvidenceChanged) => break,
                    Err(error) => return Err(error),
                };
                self.require_current(generation)?;
                let response = worker
                    .request(WorkerCommand::Analyze {
                        as_of_utc_ms: Utc::now().timestamp_millis(),
                        items,
                    })
                    .await?;
                self.require_current(generation)?;
                let WorkerOutput::Analyzed { items } = response else {
                    return Err(AnalysisError::Execution(
                        "Unexpected analysis response".into(),
                    ));
                };
                let batch = checkpoints(revisions, items)?;
                self.repository.save_analysis_checkpoints(batch).await?;
            }
        }
        self.require_current(generation)?;
        let entries = manifest(&self.repository).await?;
        self.require_current(generation)?;
        analysis_from_manifest(entries)
    }

    async fn analyze_exclusive(
        self: &Rc<Self>,
        generation: u64,
    ) -> Result<AnalysisResult, AnalysisError> {
        self.require_current(generation)?;
        match LockManager::from_navigator(&self.window.navigator()) {
            Ok(manager) => {
                let coordinator = self.clone();
                BrowserLockService::new(manager)
                    .exclusive("zipeek-pedagogy-analysis", move || async move {
                        coordinator.analyze(generation).await
                    })
                    .await
            }
            Err(error) => {
                log::warn!("Analysis coordination lock unavailable: {error}");
                self.analyze(generation).await
            }
        }
    }

    async fn run(self: Rc<Self>) {
        loop {
            let (mode, generation, revision) = {
                let mut control = self.control.borrow_mut();
                if !matches!(control.mode, AnalysisMode::Enabled | AnalysisMode::Disabled) {
                    control.running = false;
                    return;
                }
                (control.mode.clone(), control.generation, control.requested)
            };
            let result = if mode == AnalysisMode::Enabled {
                self.publish.emit(AnalysisState::Running);
                self.analyze_exclusive(generation)
                    .await
                    .map(|result| AnalysisState::Ready(Rc::new(result)))
            } else {
                self.publish.emit(AnalysisState::Checking);
                match self.worker() {
                    Ok(worker) => {
                        let result = worker
                            .health()
                            .await
                            .map(|()| AnalysisState::DisabledChecked)
                            .map_err(AnalysisError::from);
                        worker.close();
                        result
                    }
                    Err(error) => Err(error),
                }
            };
            let (next, obsolete, failed_worker) = {
                let mut control = self.control.borrow_mut();
                let current = control.mode == mode && control.generation == generation;
                let newer = control.requested != revision;
                let obsolete = !current || newer;
                let failed_worker = if current && result.is_err() {
                    control.worker.take()
                } else {
                    None
                };
                let next = obsolete
                    && (control.mode == AnalysisMode::Enabled
                        || (control.mode == AnalysisMode::Disabled && newer));
                if !next {
                    control.running = false;
                }
                (next, obsolete, failed_worker)
            };
            if let Some(worker) = failed_worker {
                worker.close();
            }
            if next {
                continue;
            }
            if !obsolete {
                self.publish
                    .emit(result.unwrap_or_else(|error| AnalysisState::Failed(Rc::new(error))));
            }
            return;
        }
    }
}
