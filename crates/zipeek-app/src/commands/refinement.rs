use crate::services::refinement::NativeRefinement;
use tauri::{State, command};
use zipeek_db::refinement::{
    EnqueueRequest, EnqueueResult, HistoryRequest, RefinementError, RefinementHistory,
    RefinementStatus, WorkerConfig, WorkerStatus,
};

#[command]
pub fn refinement_start(
    config: WorkerConfig,
    service: State<'_, NativeRefinement>,
) -> Result<WorkerStatus, RefinementError> {
    service.start(config)
}

#[command]
pub fn refinement_stop(service: State<'_, NativeRefinement>) -> WorkerStatus {
    service.stop()
}

#[command]
pub fn refinement_worker_status(service: State<'_, NativeRefinement>) -> WorkerStatus {
    service.worker_status()
}

#[command]
pub async fn refinement_status(
    service: State<'_, NativeRefinement>,
) -> Result<RefinementStatus, RefinementError> {
    Ok(service.status().await)
}

#[command]
pub async fn refinement_enqueue(
    request: EnqueueRequest,
    service: State<'_, NativeRefinement>,
) -> Result<EnqueueResult, RefinementError> {
    service.enqueue(request.entry_id).await
}

#[command]
pub async fn refinement_history(
    request: HistoryRequest,
    service: State<'_, NativeRefinement>,
) -> Result<RefinementHistory, RefinementError> {
    service.history(request).await
}
