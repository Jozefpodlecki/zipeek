use std::{cell::Cell, rc::Rc};

#[derive(Default)]
struct Lifecycle {
    generation: Cell<u64>,
    active: Cell<Option<u64>>,
    closed: Cell<bool>,
}

#[derive(Clone, Default)]
pub struct RequestScope(Rc<Lifecycle>);

impl RequestScope {
    pub fn begin(&self) -> RequestTicket {
        self.invalidate();
        let generation = self.0.generation.get();
        if !self.0.closed.get() {
            self.0.active.set(Some(generation));
        }
        RequestTicket {
            scope: self.clone(),
            generation,
        }
    }

    pub fn try_begin(&self) -> Option<RequestTicket> {
        if self.0.closed.get() || self.0.active.get().is_some() {
            None
        } else {
            Some(self.begin())
        }
    }

    pub fn close(&self) {
        self.0.closed.set(true);
        self.invalidate();
    }

    pub fn invalidate(&self) {
        self.0
            .generation
            .set(self.0.generation.get().wrapping_add(1));
        self.0.active.set(None);
    }
}

pub struct RequestTicket {
    scope: RequestScope,
    generation: u64,
}

impl RequestTicket {
    pub fn id(&self) -> u64 {
        self.generation
    }

    pub fn is_current(&self) -> bool {
        self.scope.0.active.get() == Some(self.generation)
    }

    pub fn complete(self) -> bool {
        if !self.is_current() {
            return false;
        }
        self.scope.0.active.set(None);
        true
    }
}

impl Drop for RequestTicket {
    fn drop(&mut self) {
        if self.is_current() {
            self.scope.0.active.set(None);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::RequestScope;

    #[test]
    fn abandoned_operation_releases_admission() {
        let scope = RequestScope::default();
        let ticket = scope.try_begin().unwrap();
        assert!(scope.try_begin().is_none());
        drop(ticket);
        assert!(scope.try_begin().is_some());
    }

    #[test]
    fn obsolete_ticket_drop_does_not_release_new_operation() {
        let scope = RequestScope::default();
        let old = scope.begin();
        let current = scope.begin();
        drop(old);
        assert!(current.is_current());
        assert!(scope.try_begin().is_none());
        assert!(current.complete());
        assert!(scope.try_begin().is_some());
    }

    #[test]
    fn superseded_completion_cannot_publish_or_release_admission() {
        let scope = RequestScope::default();
        let old = scope.begin();
        let current = scope.begin();
        assert!(!old.complete());
        assert!(scope.try_begin().is_none());
        assert!(current.complete());
    }

    #[test]
    fn identity_invalidation_allows_a_fresh_request() {
        let scope = RequestScope::default();
        let old = scope.begin();
        scope.invalidate();
        let current = scope.try_begin().unwrap();
        assert!(!old.complete());
        assert!(current.complete());
    }

    #[test]
    fn closed_owner_cannot_be_revived_by_retained_callbacks() {
        let scope = RequestScope::default();
        let old = scope.begin();
        scope.close();
        scope.invalidate();
        assert!(!old.complete());
        assert!(scope.try_begin().is_none());
        assert!(!scope.begin().complete());
    }
}
