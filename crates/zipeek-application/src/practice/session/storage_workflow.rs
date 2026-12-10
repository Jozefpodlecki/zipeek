use super::{
    PracticeSession, SessionInventoryPort, SessionStateError, SESSION_KEY_PREFIX,
    completed_removal_allowed, decode_stored_session,
    ensure_new_session_allowed, inspect_inventory, session_storage_key,
};

pub trait SessionStoragePort: SessionInventoryPort {
    fn load_session(&self, id: &str) -> Result<PracticeSession, Self::Error>;
    fn write_session(&self, session: &PracticeSession) -> Result<(), Self::Error>;
    fn remove_record(&self, key: &str) -> Result<(), Self::Error>;
}

pub fn create_session<P: SessionStoragePort>(
    port: &P,
    session: &PracticeSession,
) -> Result<(), P::Error> {
    session.validate()?;
    let key = session_storage_key(session.id.as_str())?;
    if port.read_record(&key)?.is_some() {
        return Err(SessionStateError::OutOfDate.into());
    }
    ensure_new_session_allowed(&inspect_inventory(port)?)?;
    port.write_session(session)
}

pub fn save_session<P: SessionStoragePort>(
    port: &P,
    session: &PracticeSession,
) -> Result<PracticeSession, P::Error> {
    session.validate()?;
    let stored = port.load_session(session.id.as_str())?;
    let saved = stored.merge_successor(session)?;
    port.write_session(&saved)?;
    Ok(saved)
}

pub fn remove_completed_session<P: SessionStoragePort>(
    port: &P,
    session: &PracticeSession,
) -> Result<(), P::Error> {
    session.validate()?;
    let stored = port.load_session(session.id.as_str())?;
    completed_removal_allowed(&stored, session)?;
    port.remove_record(&session_storage_key(session.id.as_str())?)
}

pub fn discard_session<P: SessionStoragePort>(
    port: &P,
    expected: &PracticeSession,
) -> Result<(), P::Error> {
    let stored = port.load_session(expected.id.as_str())?;
    if !stored.same_progress_as(expected) {
        return Err(SessionStateError::OutOfDate.into());
    }
    port.remove_record(&session_storage_key(expected.id.as_str())?)
}

pub fn clear_invalid_sessions<P: SessionStoragePort>(port: &P) -> Result<usize, P::Error> {
    let inventory = inspect_inventory(port)?;
    for id in &inventory.invalid_ids {
        let key = format!("{SESSION_KEY_PREFIX}{id}");
        match port.read_record(&key)? {
            None => {}
            Some(raw) if decode_stored_session(id, &raw).is_ok() => {
                return Err(SessionStateError::OutOfDate.into());
            }
            Some(_) => port.remove_record(&key)?,
        }
    }
    Ok(inventory.invalid_ids.len())
}
