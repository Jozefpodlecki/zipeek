use std::{
    collections::HashMap,
    sync::Mutex,
    time::{Duration, Instant},
};
use tokio::sync::watch;
use zipeek_db::contracts::*;

use crate::database::DatabaseError;

// Retain idle generations to reject delayed IPC, without retaining every mounted provider forever.
const IDLE_RETENTION: Duration = Duration::from_secs(600);
const MAX_SCOPES: usize = 256;

struct Scope {
    generation: u64,
    stop: watch::Sender<Option<QueryStopReason>>,
    touched: Instant,
}

impl Scope {
    fn new(generation: u64, now: Instant) -> Self {
        let (stop, _) = watch::channel(None);
        Self {
            generation,
            stop,
            touched: now,
        }
    }

    fn stop(&self, reason: QueryStopReason) {
        self.stop.send_if_modified(|state| {
            if state.is_some() {
                return false;
            }
            *state = Some(reason);
            true
        });
    }
}

#[derive(Default)]
pub struct DictionarySearchScopes(Mutex<HashMap<String, Scope>>);

impl DictionarySearchScopes {
    pub fn subscribe(
        &self,
        identity: &DictionaryRequestIdentity,
    ) -> Result<watch::Receiver<Option<QueryStopReason>>, DatabaseError> {
        self.update(identity, false)
    }

    pub fn cancel(&self, identity: &DictionaryRequestIdentity) -> Result<(), DatabaseError> {
        match self.update(identity, true) {
            Ok(_) | Err(DatabaseError::Superseded) => Ok(()),
            Err(error) => Err(error),
        }
    }

    fn update(
        &self,
        identity: &DictionaryRequestIdentity,
        cancel: bool,
    ) -> Result<watch::Receiver<Option<QueryStopReason>>, DatabaseError> {
        if identity.scope.len() != 36
            || !identity.scope.bytes().enumerate().all(|(index, byte)| {
                if matches!(index, 8 | 13 | 18 | 23) {
                    byte == b'-'
                } else {
                    byte.is_ascii_hexdigit()
                }
            })
        {
            return Err(DatabaseError::Operation(
                "Invalid dictionary request scope".into(),
            ));
        }
        let mut scopes = self
            .0
            .lock()
            .map_err(|_| DatabaseError::WorkerUnavailable)?;
        let now = Instant::now();
        scopes.retain(|_, scope| {
            scope.stop.receiver_count() > 0 || now.duration_since(scope.touched) < IDLE_RETENTION
        });
        if !scopes.contains_key(&identity.scope) && scopes.len() >= MAX_SCOPES {
            return Err(DatabaseError::Operation(
                "Too many retained dictionary request scopes".into(),
            ));
        }
        let scope = scopes
            .entry(identity.scope.clone())
            .or_insert_with(|| Scope::new(identity.generation, now));
        if identity.generation < scope.generation {
            return Err(DatabaseError::Superseded);
        }
        if identity.generation > scope.generation {
            scope.stop(QueryStopReason::Superseded);
            *scope = Scope::new(identity.generation, now);
        }
        scope.touched = now;
        if cancel {
            scope.stop(QueryStopReason::Cancelled);
        }
        Ok(scope.stop.subscribe())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn identity(scope: u8, generation: u64) -> DictionaryRequestIdentity {
        DictionaryRequestIdentity {
            scope: format!("00000000-0000-0000-0000-{scope:012x}"),
            generation,
        }
    }

    #[test]
    fn supersession_is_scoped_and_late_generation_cannot_reenter() {
        let scopes = DictionarySearchScopes::default();
        let old = scopes.subscribe(&identity(1, 1)).unwrap();
        let unrelated = scopes.subscribe(&identity(2, 1)).unwrap();
        let current = scopes.subscribe(&identity(1, 2)).unwrap();
        assert_eq!(*old.borrow(), Some(QueryStopReason::Superseded));
        assert_eq!(*current.borrow(), None);
        assert_eq!(*unrelated.borrow(), None);
        assert!(matches!(
            scopes.subscribe(&identity(1, 1)),
            Err(DatabaseError::Superseded)
        ));
        scopes.cancel(&identity(1, 1)).unwrap();
        assert_eq!(*current.borrow(), None);
    }

    #[test]
    fn cancellation_before_submission_rejects_all_queries_in_that_generation() {
        let scopes = DictionarySearchScopes::default();
        let cancelled = identity(1, 4);
        scopes.cancel(&cancelled).unwrap();
        for _ in 0..2 {
            let receiver = scopes.subscribe(&cancelled).unwrap();
            assert_eq!(*receiver.borrow(), Some(QueryStopReason::Cancelled));
        }
        let next = scopes.subscribe(&identity(1, 5)).unwrap();
        assert_eq!(*next.borrow(), None);
    }

    #[test]
    fn multiple_queries_in_same_generation_share_cancellation() {
        let scopes = DictionarySearchScopes::default();
        let identity = identity(1, 0);
        let first = scopes.subscribe(&identity).unwrap();
        let second = scopes.subscribe(&identity).unwrap();
        scopes.cancel(&identity).unwrap();
        assert_eq!(*first.borrow(), Some(QueryStopReason::Cancelled));
        assert_eq!(*second.borrow(), Some(QueryStopReason::Cancelled));
    }
}
