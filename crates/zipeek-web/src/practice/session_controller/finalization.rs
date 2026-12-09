use crate::practice::session_store::{PracticeSessionStore};
use zipeek_application::practice::session::{PracticeSession, PracticeSessionId};
use crate::settings::PreferencesService;
use zipeek_application::preferences::EvidenceSubmission;
use zipeek_pedagogy::RecognitionPolicy;

use super::SessionLaunchError;

#[derive(Clone)]
pub(super) struct SessionFinalizer {
    store: PracticeSessionStore,
    preferences: PreferencesService,
}

pub(super) struct LearningPreferences {
    recognition_policy: RecognitionPolicy,
    evidence_submission: EvidenceSubmission,
}

impl SessionFinalizer {
    pub fn new(store: PracticeSessionStore, preferences: PreferencesService) -> Self {
        Self { store, preferences }
    }

    pub fn capture(&self) -> Result<LearningPreferences, SessionLaunchError> {
        let preferences = self.preferences.read_checked().map_err(SessionLaunchError::RecognitionPolicy)?;
        if !preferences.recognition_policy.valid() {
            return Err(SessionLaunchError::RecognitionPolicy("Invalid recognition policy".into()));
        }
        Ok(LearningPreferences {
            recognition_policy: preferences.recognition_policy,
            evidence_submission: preferences.evidence_submission,
        })
    }

    pub async fn persist(&self, mut session: PracticeSession, preferences: LearningPreferences) -> Result<PracticeSessionId, SessionLaunchError> {
        session.recognition_policy = preferences.recognition_policy;
        session.evidence_submission = if session.session_mode.is_endless() {
            EvidenceSubmission::Incremental
        } else {
            preferences.evidence_submission
        };
        session.validate().map_err(SessionLaunchError::InvalidSession)?;
        self.store.create(&session).await.map_err(SessionLaunchError::Persistence)?;
        Ok(session.id)
    }
}
