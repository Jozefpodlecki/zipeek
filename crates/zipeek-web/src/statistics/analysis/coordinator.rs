use std::{cell::RefCell, rc::Rc};

use chrono::Utc;
use wasm_bindgen_futures::spawn_local;
use web_sys::{Document, Window};
use yew::Callback;
use zipeek_browser::pedagogy_worker::PedagogyWorker;
use zipeek_browser::storage::{BrowserLockService, LockManager};
use zipeek_pedagogy::worker_wire::{WorkerCommand, WorkerOutput};

use super::{
    AnalysisError, AnalysisResult, AnalysisState,
    evidence::{committed_batch, manifest},
};
use zipeek_services::learning::LearningHistoryRepository;
use zipeek_application::statistics::{AnalysisAdmission, AnalysisDisposition, AnalysisEvidenceError, AnalysisMode, AnalysisRequest, AnalysisRun, AnalysisSchedule, analysis_from_manifest, checkpoints, pending_batches};

struct Control {
    schedule: AnalysisSchedule,
    worker: Option<PedagogyWorker>,
}

pub struct AnalysisCoordinator {
    repository: LearningHistoryRepository,
    window: Window,
    document: Document,
    publish: Callback<AnalysisState>,
    control: RefCell<Control>,
}

impl AnalysisCoordinator {
    pub fn new(
        repository: LearningHistoryRepository,
        window: Window,
        document: Document,
        publish: Callback<AnalysisState>,
    ) -> Self {
        Self {
            repository,
            window,
            document,
            publish,
            control: RefCell::new(Control {
                schedule: AnalysisSchedule::default(),
                worker: None,
            }),
        }
    }

    pub fn configure(self: &Rc<Self>, mode: AnalysisMode) {
        let old_worker = {
            let mut control = self.control.borrow_mut();
            if !control.schedule.configure(mode.clone()) {
                return;
            }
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
        self.schedule(AnalysisRequest::Automatic);
    }

    pub fn refresh(self: &Rc<Self>) {
        self.schedule(AnalysisRequest::Manual);
    }

    fn schedule(self: &Rc<Self>, request: AnalysisRequest) {
        let admission = self.control.borrow_mut().schedule.request(request);
        if admission == AnalysisAdmission::Launch {
            let coordinator = self.clone();
            spawn_local(async move { coordinator.run().await });
        }
    }

    fn require_current(&self, run: &AnalysisRun) -> Result<(), AnalysisError> {
        if self.control.borrow().schedule.is_current_analysis(run) {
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

    async fn analyze(&self, run: &AnalysisRun) -> Result<AnalysisResult, AnalysisError> {
        self.require_current(run)?;
        for _ in 0..3 {
            self.require_current(run)?;
            let entries = manifest(&self.repository).await?;
            self.require_current(run)?;
            let batches = pending_batches(&entries);
            if batches.is_empty() {
                return Ok(analysis_from_manifest(entries)?);
            }
            let worker = self.worker()?;
            for revisions in batches {
                self.require_current(run)?;
                let items = match committed_batch(&self.repository, &revisions).await {
                    Ok(items) => items,
                    Err(AnalysisError::Evidence(AnalysisEvidenceError::Changed)) => break,
                    Err(error) => return Err(error),
                };
                self.require_current(run)?;
                let response = worker
                    .request(WorkerCommand::Analyze {
                        as_of_utc_ms: Utc::now().timestamp_millis(),
                        items,
                    })
                    .await?;
                self.require_current(run)?;
                let WorkerOutput::Analyzed { items } = response else {
                    return Err(AnalysisError::Execution(
                        "Unexpected analysis response".into(),
                    ));
                };
                let batch = checkpoints(revisions, items)?;
                self.repository.save_analysis_checkpoints(batch).await?;
            }
        }
        self.require_current(run)?;
        let entries = manifest(&self.repository).await?;
        self.require_current(run)?;
        Ok(analysis_from_manifest(entries)?)
    }

    async fn analyze_exclusive(
        self: &Rc<Self>,
        run: &AnalysisRun,
    ) -> Result<AnalysisResult, AnalysisError> {
        self.require_current(run)?;
        match LockManager::from_navigator(&self.window.navigator()) {
            Ok(manager) => {
                let coordinator = self.clone();
                let run = (*run).clone();
                BrowserLockService::new(manager)
                    .exclusive("zipeek-pedagogy-analysis", move || async move {
                        coordinator.analyze(&run).await
                    })
                    .await
            }
            Err(error) => {
                log::warn!("Analysis coordination lock unavailable: {error}");
                self.analyze(run).await
            }
        }
    }

    async fn run(self: Rc<Self>) {
        loop {
            let run = self.control.borrow_mut().schedule.next_run();
            let Some(run) = run else {
                return;
            };
            let result = if run.mode() == &AnalysisMode::Enabled {
                self.publish.emit(AnalysisState::Running);
                self.analyze_exclusive(&run)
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
            let (completion, failed_worker) = {
                let mut control = self.control.borrow_mut();
                let completion = control.schedule.complete(&run, result.is_err());
                let failed_worker = if completion.reset_worker {
                    control.worker.take()
                } else {
                    None
                };
                (completion, failed_worker)
            };
            if let Some(worker) = failed_worker {
                worker.close();
            }
            match completion.disposition {
                AnalysisDisposition::Continue => continue,
                AnalysisDisposition::Publish => self.publish.emit(
                    result.unwrap_or_else(|error| AnalysisState::Failed(Rc::new(error))),
                ),
                AnalysisDisposition::Discard => {}
            }
            return;
        }
    }
}
