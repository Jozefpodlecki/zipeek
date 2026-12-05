use zipeek_pedagogy::{
    learning::analysis::analyze_recognition_batch,
    worker_wire::{WorkerCommand, WorkerFailure, WorkerOutput, WorkerRequest, WorkerResponse},
};

pub fn handle(request: WorkerRequest) -> WorkerResponse {
    let outcome = if request.correlation_id.0 == 0 {
        Err(WorkerFailure::InvalidRequest(
            "Invalid correlation identifier".into(),
        ))
    } else {
        match request.command {
            WorkerCommand::GetHealth => Ok(WorkerOutput::Healthy),
            WorkerCommand::Analyze {
                as_of_utc_ms,
                items,
            } => analyze_recognition_batch(as_of_utc_ms, items)
                .map(|items| WorkerOutput::Analyzed { items })
                .map_err(WorkerFailure::Analysis),
        }
    };
    WorkerResponse {
        correlation_id: Some(request.correlation_id),
        outcome,
    }
}
