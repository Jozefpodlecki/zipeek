use crate::practice::session_store::{PracticeSessionError, PracticeSessionStore};
use zipeek_application::practice::GenerationError;
use zipeek_application::practice::session::PracticeSession;
use zipeek_application::practice::session::GenerationIdentity;

pub async fn reconcile_generation(
    store: &PracticeSessionStore,
    session_id: &str,
    identity: GenerationIdentity,
    generated: Result<String, GenerationError>,
) -> Option<Result<PracticeSession, PracticeSessionError>> {
    let result = store
        .update(session_id, move |current| {
            identity.reconcile(current, generated).map_err(PracticeSessionError::from)
        })
        .await;
    match result {
        Err(PracticeSessionError::NotFound) => None,
        other => Some(other),
    }
}
