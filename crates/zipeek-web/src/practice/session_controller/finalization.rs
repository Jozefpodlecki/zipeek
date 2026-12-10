use crate::practice::session_store::PracticeSessionStore;
use crate::settings::PreferencesService;
use zipeek_application::practice::session::{
    LearningPreferences, PracticeSession, PracticeSessionId,
};

use super::SessionLaunchError;

#[derive(Clone)]
pub(super) struct SessionFinalizer {
    store: PracticeSessionStore,
    preferences: PreferencesService,
}

impl SessionFinalizer {
    pub fn new(store: PracticeSessionStore, preferences: PreferencesService) -> Self {
        Self { store, preferences }
    }

    pub fn capture(&self) -> Result<LearningPreferences, SessionLaunchError> {
        let preferences = self
            .preferences
            .read_checked()
            .map_err(SessionLaunchError::RecognitionPolicy)?;
        LearningPreferences::new(
            preferences.recognition_policy,
            preferences.evidence_submission,
        )
        .map_err(SessionLaunchError::RecognitionPolicy)
    }

    pub async fn persist(
        &self,
        session: PracticeSession,
        preferences: LearningPreferences,
    ) -> Result<PracticeSessionId, SessionLaunchError> {
        let session = preferences
            .prepare(session)
            .map_err(SessionLaunchError::InvalidSession)?;
        self.store
            .create(&session)
            .await
            .map_err(SessionLaunchError::Persistence)?;
        Ok(session.id)
    }
}
