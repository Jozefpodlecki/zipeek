use std::rc::Rc;

use yew::prelude::*;

use crate::practice::session_store::PracticeSession;
use crate::practice::session_store::PracticeSessionError;

#[derive(Clone, PartialEq, Eq, Default)]
pub(super) struct SessionState {
    pub snapshot: Option<Result<PracticeSession, PracticeSessionError>>,
}

pub(super) enum SessionAction {
    Replace(Option<Result<PracticeSession, PracticeSessionError>>),
}

impl Reducible for SessionState {
    type Action = SessionAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        match action {
            SessionAction::Replace(snapshot) => Rc::new(Self { snapshot }),
        }
    }
}

