use crate::app::unavailable_session_exercise;
use zipeek_application::practice::session::*;
use zipeek_browser::storage::BrowserLockError;
use zipeek_services::dictionary::Database;

use super::super::PracticeSessionError;
use super::{PracticeSessionStore, transaction::GENERATION_LOCK_NAME};

impl PracticeSessionStore {
    pub async fn restore(
        &self,
        id: &str,
        database: &Database,
    ) -> Result<(PracticeSession, Option<u64>), PracticeSessionError> {
        let locks = self.lock_service()?;
        let lease = if !self.load(id)?.is_completed() {
            self.acquire_session(id).await?
        } else {
            None
        };
        let store = self.clone();
        let owned_id = id.to_owned();
        let catalogue = database.clone();
        let recovery = locks
            .try_exclusive(GENERATION_LOCK_NAME, move || async move {
                store.restore_locked(&owned_id, true, &catalogue).await
            })
            .await;
        let result = match recovery {
            Err(PracticeSessionError::Lock(BrowserLockError::Busy)) => {
                self.restore_locked(id, false, database).await
            }
            result => result,
        };
        if result.is_err() {
            self.release_lease(lease).await?;
        }
        result.map(|session| (session, lease))
    }

    async fn restore_locked(
        &self,
        id: &str,
        recover_generation: bool,
        database: &Database,
    ) -> Result<PracticeSession, PracticeSessionError> {
        let store = self.clone();
        let id = id.to_owned();
        let database = database.clone();
        self.locked(move || async move {
            restore_session(&store, &id, recover_generation, |saved| {
                if !saved.is_completed() {
                    if let Some(code) = unavailable_session_exercise(&database, saved) {
                        return Err(PracticeSessionError::UnregisteredExercise(code.to_owned()));
                    }
                    saved.validate_catalogue_configurations(database.exercise_definitions())?;
                    zipeek_application::practice::session::SessionRequirements::for_saved_session(
                        saved,
                        database.exercise_definitions(),
                    )
                    .map_err(|error| {
                        PracticeSessionError::CatalogueRequirements(error.to_string())
                    })?;
                }
                Ok(())
            })
        })
        .await
    }
}
