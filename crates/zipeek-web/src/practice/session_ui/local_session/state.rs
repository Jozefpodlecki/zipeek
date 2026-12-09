use std::rc::Rc;

use yew::prelude::*;

use crate::practice::session_store::{PracticeSessionError};
use zipeek_application::practice::session::{PracticeSession, PracticeSessionId};

#[derive(Clone, PartialEq, Eq, Default)]
pub struct SessionState {
    pub snapshot: Option<Result<PracticeSession, PracticeSessionError>>,
    epoch: u32,
}

#[derive(Clone)]
pub struct OperationIdentity {
    epoch: u32,
    session_id: PracticeSessionId,
    revision: u64,
}

impl SessionState {
    pub fn operation(&self, saved: &PracticeSession) -> OperationIdentity {
        OperationIdentity {
            epoch: self.epoch,
            session_id: saved.id.clone(),
            revision: saved.revision,
        }
    }
}

pub enum SessionAction {
    BeginRestore(u32),
    Restored {
        epoch: u32,
        result: Result<PracticeSession, PracticeSessionError>,
    },
    Applied {
        identity: OperationIdentity,
        result: Result<PracticeSession, PracticeSessionError>,
    },
    Observed {
        identity: OperationIdentity,
        result: Result<PracticeSession, PracticeSessionError>,
    },
}

impl Reducible for SessionState {
    type Action = SessionAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let action = match action {
            SessionAction::Observed { identity, result } => {
                if matches!(&self.snapshot, Some(Ok(current)) if current.is_completed()) {
                    return self;
                }
                SessionAction::Applied { identity, result }
            }
            other => other,
        };
        let next = match action {
            SessionAction::BeginRestore(epoch) => Self {
                snapshot: None,
                epoch,
            },
            SessionAction::Restored { epoch, result } if self.epoch == epoch => Self {
                snapshot: Some(result),
                epoch,
            },
            SessionAction::Applied { identity, result } if self.epoch == identity.epoch => {
                let Some(Ok(current)) = &self.snapshot else {
                    return self;
                };
                if current.id != identity.session_id || current.revision < identity.revision {
                    return self;
                }
                let applicable = match &result {
                    Ok(saved) => saved.id == current.id && saved.revision >= current.revision,
                    Err(_) => current.revision == identity.revision,
                };
                if !applicable {
                    return self;
                }
                Self {
                    snapshot: Some(result),
                    epoch: self.epoch,
                }
            }
            _ => return self,
        };
        if next == *self { self } else { Rc::new(next) }
    }
}
