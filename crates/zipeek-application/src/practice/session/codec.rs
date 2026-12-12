use super::{MAX_STORED_SESSION_BYTES, PracticeSession, SessionStateError};

pub fn decode_stored_session(id: &str, raw: &str) -> Result<PracticeSession, SessionStateError> {
    if raw.len() > MAX_STORED_SESSION_BYTES {
        return Err(SessionStateError::InvalidStoredSession);
    }
    let session: PracticeSession =
        serde_json::from_str(raw).map_err(|_| SessionStateError::InvalidStoredSession)?;
    session.validate()?;
    if session.id.as_str() != id {
        return Err(SessionStateError::WrongSession);
    }
    Ok(session)
}

pub fn encode_stored_session(session: &PracticeSession) -> Result<String, SessionStateError> {
    session.validate()?;
    let json =
        serde_json::to_string(session).map_err(|_| SessionStateError::InvalidStoredSession)?;
    if json.len() > MAX_STORED_SESSION_BYTES {
        return Err(SessionStateError::InvalidStoredSession);
    }
    Ok(json)
}
