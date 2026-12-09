use zipeek_application::practice::session::SessionStateError;
use super::super::{PracticeSessionError};
use zipeek_application::practice::session::{PracticeSession, session_storage_key};
use zipeek_application::practice::session::{decode_stored_session, encode_stored_session};
use zipeek_application::practice::session::{completed_removal_allowed, ensure_new_session_allowed};
use super::PracticeSessionStore;
use zipeek_browser::js_interop::JsInteropError;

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
        decode_stored_session(id, &raw).map_err(Into::into)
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
            return Err(PracticeSessionError::State(SessionStateError::OutOfDate));
        }
        let inventory = self.recoverable_sessions()?;
        ensure_new_session_allowed(&inventory)?;
        self.write(session)
    }

    pub(super) fn save_locked(&self, session: &PracticeSession) -> Result<PracticeSession, PracticeSessionError> {
        session.validate()?;
        let stored = self.load(session.id.as_str())?;
        let saved = stored.merge_successor(session)?;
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
        let json = encode_stored_session(session)?;
        let key = session_storage_key(session.id.as_str())?;
        self.storage
            .set_item(&key, &json)
            .map_err(|error| JsInteropError::new("Saving Practice session", error))?;
        Ok(())
    }

    pub(super) fn discard_locked(&self, expected: &PracticeSession) -> Result<(), PracticeSessionError> {
        let stored = self.load(expected.id.as_str())?;
        if !stored.same_progress_as(expected) {
            return Err(PracticeSessionError::State(SessionStateError::OutOfDate));
        }
        let key = session_storage_key(expected.id.as_str())?;
        self.storage
            .remove_item(&key)
            .map_err(|error| JsInteropError::new("Removing Practice session", error))?;
        self.notifications.publish();
        Ok(())
    }
}
