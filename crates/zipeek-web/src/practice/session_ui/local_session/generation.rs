use zipeek_application::practice::session::SessionStateError;
use zipeek_application::practice::GenerationError;
use crate::practice::session_store::{PracticeSessionError, PracticeSessionStore};
use zipeek_application::practice::session::{PracticeSession};

pub async fn reconcile_generation(
    store: &PracticeSessionStore,
    session_id: &str,
    step_id: &str,
    attempt: u32,
    generated: Result<String, GenerationError>,
) -> Option<Result<PracticeSession, PracticeSessionError>> {
    let step_id = step_id.to_owned();
    let result = store
        .update(session_id, move |current| {
            let update = match generated {
                Ok(instance) => current.generation_succeeded(&step_id, attempt, instance),
                Err(error) => current.generation_failed(&step_id, attempt, error.into_failure()),
            };
            match update {
                Ok(()) => {
                    if !current.is_completed() {
                        current.start_current()?;
                    }
                    Ok(true)
                }
                Err(
                    SessionStateError::StaleGeneration
                    | SessionStateError::NotReady
                    | SessionStateError::AlreadyFinished,
                ) => Ok(false),
                Err(error) => Err(error.into()),
            }
        })
        .await;
    match result {
        Err(PracticeSessionError::NotFound) => None,
        other => Some(other),
    }
}
