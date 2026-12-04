use super::failure::DatabaseFailure;
use crate::platform::database::context::DatabaseStatus;
use crate::platform::database::queries::DatabaseInfo;
use std::rc::Rc;
use yew::Reducible;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DatabaseState {
    pub request: u64,
    pub status: DatabaseStatus,
}

pub enum DatabaseAction {
    Retry(u64),
    Opened(u64, DatabaseInfo),
    Failed(u64, DatabaseFailure),
}

impl Default for DatabaseState {
    fn default() -> Self {
        Self {
            request: 0,
            status: DatabaseStatus::Loading,
        }
    }
}

impl Reducible for DatabaseState {
    type Action = DatabaseAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        match action {
            DatabaseAction::Retry(request) => Self {
                request,
                status: DatabaseStatus::Loading,
            }
            .into(),
            DatabaseAction::Opened(request, info)
                if request == self.request && self.status == DatabaseStatus::Loading =>
            {
                Self {
                    request,
                    status: DatabaseStatus::Ready(info),
                }
                .into()
            }
            DatabaseAction::Failed(request, error)
                if request == self.request && self.status == DatabaseStatus::Loading =>
            {
                Self {
                    request,
                    status: DatabaseStatus::Failed(error),
                }
                .into()
            }
            _ => self,
        }
    }
}
