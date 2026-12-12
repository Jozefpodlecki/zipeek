use super::{PracticeSession, SESSION_KEY_PREFIX, SessionStateError, decode_stored_session};

pub fn completed_removal_allowed(
    stored: &PracticeSession,
    expected: &PracticeSession,
) -> Result<(), SessionStateError> {
    if !expected.is_completed() {
        return Err(SessionStateError::NotReady);
    }
    if !stored.is_completed() || !stored.same_progress_as(expected) {
        return Err(SessionStateError::OutOfDate);
    }
    Ok(())
}

#[derive(Debug, Default)]
pub struct PracticeSessionInventory {
    pub sessions: Vec<PracticeSession>,
    pub invalid_records: usize,
    pub invalid_ids: Vec<String>,
}

pub fn ensure_new_session_allowed(
    inventory: &PracticeSessionInventory,
) -> Result<(), SessionStateError> {
    if inventory.invalid_records > 0 {
        return Err(SessionStateError::InvalidStoredSession);
    }
    if !inventory.sessions.is_empty() {
        return Err(SessionStateError::ExistingSession);
    }
    Ok(())
}

pub fn inventory_keys_match(before: &[String], after: &[String]) -> Result<(), SessionStateError> {
    if before == after {
        Ok(())
    } else {
        Err(SessionStateError::OutOfDate)
    }
}

impl PracticeSessionInventory {
    pub fn blocks_new_session(&self) -> bool {
        self.invalid_records != 0 || !self.sessions.is_empty()
    }

    pub fn blocks_update_installation(&self) -> bool {
        self.invalid_records > 0 || self.sessions.iter().any(PracticeSession::is_completed)
    }

    pub fn add_record(&mut self, id: &str, raw: &str) {
        match decode_stored_session(id, raw) {
            Ok(session) => self.sessions.push(session),
            Err(_) => {
                self.invalid_records += 1;
                self.invalid_ids.push(id.to_owned());
            }
        }
    }

    pub fn order_for_recovery(&mut self) {
        self.sessions.sort_by(|left, right| {
            right
                .is_completed()
                .cmp(&left.is_completed())
                .then_with(|| left.id.cmp(&right.id))
        });
    }
}

pub trait SessionInventoryPort {
    type Error: From<SessionStateError>;

    fn inventory_keys(&self) -> Result<Vec<String>, Self::Error>;
    fn read_record(&self, key: &str) -> Result<Option<String>, Self::Error>;
}

pub fn inspect_inventory<P: SessionInventoryPort>(
    port: &P,
) -> Result<PracticeSessionInventory, P::Error> {
    let keys = port.inventory_keys()?;
    let mut inventory = PracticeSessionInventory::default();
    for key in &keys {
        let Some(id) = key.strip_prefix(SESSION_KEY_PREFIX) else {
            continue;
        };
        let raw = port.read_record(key)?.ok_or(SessionStateError::OutOfDate)?;
        inventory.add_record(id, &raw);
    }
    inventory_keys_match(&keys, &port.inventory_keys()?)?;
    inventory.order_for_recovery();
    Ok(inventory)
}
