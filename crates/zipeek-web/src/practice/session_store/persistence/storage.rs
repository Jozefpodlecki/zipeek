use zipeek_application::practice::session::*;
use zipeek_browser::js_interop::JsInteropError;

use super::super::PracticeSessionError;
use super::PracticeSessionStore;

impl PracticeSessionStore {
    pub async fn create(&self, session: &PracticeSession) -> Result<(), PracticeSessionError> {
        let lease = self.acquire_session(session.id.as_str()).await?;
        let store = self.clone();
        let session = session.clone();
        let result = self
            .locked(move || async move { store.create_locked(&session) })
            .await;
        if result.is_err() {
            self.release_lease(lease).await?;
        }
        result
    }

    pub async fn save(
        &self,
        session: &PracticeSession,
    ) -> Result<PracticeSession, PracticeSessionError> {
        let store = self.clone();
        let session = session.clone();
        self.locked(move || async move {
            store.ensure_session_access(session.id.as_str()).await?;
            store.save_locked(&session)
        })
        .await
    }

    pub fn load(&self, id: &str) -> Result<PracticeSession, PracticeSessionError> {
        self.ensure_current()?;
        let key = session_storage_key(id)?;
        let raw = self
            .storage
            .get_item(&key)
            .map_err(|error| JsInteropError::new("Reading Practice session", error))?
            .ok_or(PracticeSessionError::NotFound)?;
        let session = decode_stored_session(id, &raw)?;
        self.ensure_current()?;
        Ok(session)
    }

    fn create_locked(&self, session: &PracticeSession) -> Result<(), PracticeSessionError> {
        create_session(self, session)
    }

    pub(super) fn save_locked(
        &self,
        session: &PracticeSession,
    ) -> Result<PracticeSession, PracticeSessionError> {
        save_session(self, session)
    }

    pub(super) fn remove_completed_locked(
        &self,
        session: &PracticeSession,
    ) -> Result<(), PracticeSessionError> {
        remove_completed_session(self, session)
    }

    pub(super) fn write(&self, session: &PracticeSession) -> Result<(), PracticeSessionError> {
        self.persist_record(session)?;
        self.notifications.publish();
        Ok(())
    }

    pub(super) fn persist_record(
        &self,
        session: &PracticeSession,
    ) -> Result<(), PracticeSessionError> {
        self.ensure_current()?;
        let json = encode_stored_session(session)?;
        let key = session_storage_key(session.id.as_str())?;
        self.ensure_current()?;
        self.storage
            .set_item(&key, &json)
            .map_err(|error| JsInteropError::new("Saving Practice session", error))?;
        self.ensure_current()
    }

    pub(super) fn discard_locked(
        &self,
        expected: &PracticeSession,
    ) -> Result<(), PracticeSessionError> {
        discard_session(self, expected)
    }
}

impl SessionStoragePort for PracticeSessionStore {
    fn load_session(&self, id: &str) -> Result<PracticeSession, Self::Error> {
        self.load(id)
    }

    fn write_session(&self, session: &PracticeSession) -> Result<(), Self::Error> {
        self.write(session)
    }

    fn remove_record(&self, key: &str) -> Result<(), Self::Error> {
        self.ensure_current()?;
        self.storage
            .remove_item(key)
            .map_err(|error| JsInteropError::new("Removing Practice session", error))?;
        self.ensure_current()?;
        self.notifications.publish();
        Ok(())
    }
}
