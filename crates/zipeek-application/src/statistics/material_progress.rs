use std::rc::Rc;
use zipeek_core::material::Revision;
use zipeek_db::learning::material_progress::MaterialProgress;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MaterialProgressFailure<E> {
    Query(E),
    RevisionExhausted,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MaterialProgressStatus {
    Loading,
    Ready,
    Failed,
}

type ProgressRows = Rc<[MaterialProgress]>;

#[derive(Clone, PartialEq)]
enum ProgressState<E> {
    Idle,
    Loading { revision: Revision, previous: Option<ProgressRows>, rerun: bool },
    Ready(ProgressRows),
    Failed { previous: Option<ProgressRows>, error: MaterialProgressFailure<E> },
}

impl<E> ProgressState<E> {
    fn rows(&self) -> Option<&ProgressRows> {
        match self {
            Self::Ready(rows) => Some(rows),
            Self::Loading { previous, .. } | Self::Failed { previous, .. } => previous.as_ref(),
            Self::Idle => None,
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct MaterialProgressLifecycle<E> {
    revision: Revision,
    state: ProgressState<E>,
}

impl<E> Default for MaterialProgressLifecycle<E> {
    fn default() -> Self {
        Self { revision: Revision::INITIAL, state: ProgressState::Idle }
    }
}

pub enum MaterialProgressAction<E> {
    Initialize,
    Refresh,
    Completed(Revision, Result<Vec<MaterialProgress>, E>),
}

impl<E> MaterialProgressLifecycle<E> {
    pub fn rows(&self) -> Option<&[MaterialProgress]> {
        self.state.rows().map(|rows| rows.as_ref())
    }

    pub fn request(&self) -> Option<Revision> {
        match &self.state {
            ProgressState::Loading { revision, .. } => Some(*revision),
            _ => None,
        }
    }

    pub fn failure(&self) -> Option<&MaterialProgressFailure<E>> {
        match &self.state {
            ProgressState::Failed { error, .. } => Some(error),
            _ => None,
        }
    }

    pub fn status(&self) -> MaterialProgressStatus {
        match &self.state {
            ProgressState::Idle | ProgressState::Loading { .. } => MaterialProgressStatus::Loading,
            ProgressState::Ready(_) => MaterialProgressStatus::Ready,
            ProgressState::Failed { .. } => MaterialProgressStatus::Failed,
        }
    }

    fn begin(&mut self, previous: Option<ProgressRows>) {
        if let Some(revision) = self.revision.next() {
            self.revision = revision;
            self.state = ProgressState::Loading { revision, previous, rerun: false };
        } else {
            self.state = ProgressState::Failed { previous, error: MaterialProgressFailure::RevisionExhausted };
        }
    }

    pub fn apply(&mut self, action: MaterialProgressAction<E>) -> bool {
        match action {
            MaterialProgressAction::Initialize => self.begin(None),
            MaterialProgressAction::Refresh => {
                if let ProgressState::Loading { rerun, .. } = &mut self.state {
                    if *rerun {
                        return false;
                    }
                    *rerun = true;
                } else {
                    self.begin(self.state.rows().cloned());
                }
            }
            MaterialProgressAction::Completed(revision, result) => {
                let ProgressState::Loading { revision: current, previous, rerun } = &self.state else {
                    return false;
                };
                if revision != *current {
                    return false;
                }
                let rerun = *rerun;
                self.state = match result {
                    Ok(rows) => ProgressState::Ready(rows.into()),
                    Err(error) => ProgressState::Failed { previous: previous.clone(), error: MaterialProgressFailure::Query(error) },
                };
                if rerun {
                    self.begin(self.state.rows().cloned());
                }
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::{MaterialProgressAction, MaterialProgressFailure, MaterialProgressLifecycle, MaterialProgressStatus};

    #[test]
    fn refresh_coalesces_and_preserves_last_successful_rows() {
        let mut lifecycle = MaterialProgressLifecycle::<&str>::default();
        lifecycle.apply(MaterialProgressAction::Initialize);
        let first = lifecycle.request().unwrap();
        assert!(lifecycle.apply(MaterialProgressAction::Refresh));
        assert!(!lifecycle.apply(MaterialProgressAction::Refresh));
        assert!(lifecycle.apply(MaterialProgressAction::Completed(first, Ok(vec![]))));
        let next = lifecycle.request().unwrap();
        assert_ne!(first, next);
        assert!(lifecycle.rows().is_some_and(|rows| rows.is_empty()));
        assert!(!lifecycle.apply(MaterialProgressAction::Completed(first, Err("obsolete"))));
        assert!(lifecycle.apply(MaterialProgressAction::Completed(next, Err("failed"))));
        assert_eq!(lifecycle.status(), MaterialProgressStatus::Failed);
        assert_eq!(lifecycle.failure(), Some(&MaterialProgressFailure::Query("failed")));
        assert!(lifecycle.rows().is_some_and(|rows| rows.is_empty()));
    }

    #[test]
    fn initialization_supersedes_inflight_request_and_drops_previous_rows() {
        let mut lifecycle = MaterialProgressLifecycle::<&str>::default();
        lifecycle.apply(MaterialProgressAction::Initialize);
        let first = lifecycle.request().unwrap();
        lifecycle.apply(MaterialProgressAction::Completed(first, Ok(vec![])));
        lifecycle.apply(MaterialProgressAction::Refresh);
        let stale = lifecycle.request().unwrap();
        assert!(lifecycle.rows().is_some());
        lifecycle.apply(MaterialProgressAction::Initialize);
        assert!(lifecycle.rows().is_none());
        assert!(!lifecycle.apply(MaterialProgressAction::Completed(stale, Ok(vec![]))));
        let current = lifecycle.request().unwrap();
        lifecycle.apply(MaterialProgressAction::Completed(current, Ok(vec![])));
        assert_eq!(lifecycle.status(), MaterialProgressStatus::Ready);
        assert!(!lifecycle.apply(MaterialProgressAction::Completed(current, Err("duplicate"))));
    }
}
