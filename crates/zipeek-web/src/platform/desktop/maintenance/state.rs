use std::rc::Rc;

use yew::prelude::*;
use zipeek_services::maintenance::UpdatePhase;
use zipeek_services::maintenance::{MaintenanceAction, ModelOverview, UpdateStatus};

#[derive(Clone, Default, PartialEq)]
pub struct MaintenanceState {
    pub update: Option<UpdateStatus>,
    pub models: Option<ModelOverview>,
    pub pending: Option<MaintenanceAction>,
    pub poll_error: Option<String>,
    pub action_error: Option<String>,
    pub hidden_version: Option<String>,
}

pub enum Action {
    Update(UpdateStatus),
    Snapshot(UpdateStatus, ModelOverview),
    PollFailed(String),
    Begin(MaintenanceAction),
    End(Option<String>),
    Later,
}

impl Reducible for MaintenanceState {
    type Action = Action;

    fn reduce(self: Rc<Self>, action: Action) -> Rc<Self> {
        let mut next = (*self).clone();
        match action {
            Action::Snapshot(update, models) => {
                next.replace_update(update);
                next.models = Some(models);
                next.poll_error = None;
            }
            Action::Update(update) => next.replace_update(update),
            Action::PollFailed(error) => next.poll_error = Some(error),
            Action::Begin(action) => {
                next.pending = Some(action);
                next.action_error = None;
            }
            Action::End(error) => {
                if error.is_some() || next.pending != Some(MaintenanceAction::InstallUpdate) {
                    next.pending = None;
                }
                next.action_error = error;
            }
            Action::Later => {
                next.hidden_version = next.update.as_ref().and_then(|u| u.version.clone())
            }
        }
        Rc::new(next)
    }
}

impl MaintenanceState {
    fn replace_update(&mut self, update: UpdateStatus) {
        if self.pending == Some(MaintenanceAction::InstallUpdate)
            && !matches!(
                update.phase,
                UpdatePhase::Preparing | UpdatePhase::Installing
            )
        {
            self.pending = None;
        }
        self.update = Some(update);
    }
}

