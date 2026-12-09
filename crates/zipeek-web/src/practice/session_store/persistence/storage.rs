use super::super::{MAX_STORED_SESSION_BYTES, PracticeSession, PracticeSessionError, session_storage_key};
use super::super::codec::decode_stored_session;
use super::super::inventory::{completed_removal_allowed, ensure_new_session_allowed};
use super::PracticeSessionStore;
use zipeek_db::wasm::JsInteropError;

impl PracticeSessionStore {
    pub async fn create(&self, session: &PracticeSession) -> Result<(), PracticeSessionError> {
        let store = self.clone();
        let session = session.clone();
        self.locked(move || async move { store.create_locked(&session) })
            .await
    }

    pub async fn save(&self, session: &PracticeSession) -> Result<PracticeSession, PracticeSessionError> {
        let store = self.clone();
        let session = session.clone();
        self.locked(move || async move { store.save_locked(&session) })
            .await
    }

    pub fn load(&self, id: &str) -> Result<PracticeSession, PracticeSessionError> {
        let key = session_storage_key(id)?;
        let raw = self
            .storage
            .get_item(&key)
            .map_err(|error| JsInteropError::new("Reading Practice session", error))?
            .ok_or(PracticeSessionError::NotFound)?;
        decode_stored_session(id, &raw)
    }

    fn create_locked(&self, session: &PracticeSession) -> Result<(), PracticeSessionError> {
        session.validate()?;
        let key = session_storage_key(session.id.as_str())?;
        if self
            .storage
            .get_item(&key)
            .map_err(|error| JsInteropError::new("Reading Practice session", error))?
            .is_some()
        {
            return Err(PracticeSessionError::OutOfDate);
        }
        let inventory = self.recoverable_sessions()?;
        ensure_new_session_allowed(&inventory)?;
        self.write(session)
    }

    pub(super) fn save_locked(&self, session: &PracticeSession) -> Result<PracticeSession, PracticeSessionError> {
        session.validate()?;
        let stored = self.load(session.id.as_str())?;
        if stored.revision.checked_add(1) != Some(session.revision)
            || stored.vocabulary != session.vocabulary
            || stored.exercise_configurations != session.exercise_configurations
            || stored.created_at != session.created_at
            || stored.scheduling_seed != session.scheduling_seed
            || stored.matching_mistake_tolerance != session.matching_mistake_tolerance
            || (stored.started_at.is_some() && stored.started_at != session.started_at)
            || (stored.completed_at.is_some() && stored.completed_at != session.completed_at)
            || stored.sentences != session.sentences
            || stored.recognition_policy != session.recognition_policy
            || stored.evidence_submission != session.evidence_submission
            || stored.session_mode != session.session_mode
            || session.current < stored.current
            || session.steps.get(..stored.current) != stored.steps.get(..stored.current)
        {
            return Err(PracticeSessionError::OutOfDate);
        }
        let mut saved = session.clone();
        saved.evidence = stored.evidence;
        saved.validate()?;
        self.write(&saved)?;
        Ok(saved)
    }

    pub(super) fn remove_completed_locked(
        &self,
        session: &PracticeSession,
    ) -> Result<(), PracticeSessionError> {
        session.validate()?;
        let stored = self.load(session.id.as_str())?;
        completed_removal_allowed(&stored, session)?;
        self.storage
            .remove_item(&session_storage_key(session.id.as_str())?)
            .map_err(|error| JsInteropError::new("Removing Practice session", error))?;
        self.notifications.publish();
        Ok(())
    }

    pub(super) fn write(&self, session: &PracticeSession) -> Result<(), PracticeSessionError> {
        self.persist_record(session)?;
        self.notifications.publish();
        Ok(())
    }

    pub(super) fn persist_record(&self, session: &PracticeSession) -> Result<(), PracticeSessionError> {
        self.ensure_current()?;
        session.validate()?;
        let json = serde_json::to_string(session)
            .map_err(|_| PracticeSessionError::InvalidStoredSession)?;
        let key = session_storage_key(session.id.as_str())?;
        if json.len() > MAX_STORED_SESSION_BYTES {
            return Err(PracticeSessionError::InvalidStoredSession);
        }
        self.storage
            .set_item(&key, &json)
            .map_err(|error| JsInteropError::new("Saving Practice session", error))?;
        Ok(())
    }

    pub(super) fn discard_locked(&self, expected: &PracticeSession) -> Result<(), PracticeSessionError> {
        let stored = self.load(expected.id.as_str())?;
        if !stored.same_progress_as(expected) {
            return Err(PracticeSessionError::OutOfDate);
        }
        let key = session_storage_key(expected.id.as_str())?;
        self.storage
            .remove_item(&key)
            .map_err(|error| JsInteropError::new("Removing Practice session", error))?;
        self.notifications.publish();
        Ok(())
    }
}
