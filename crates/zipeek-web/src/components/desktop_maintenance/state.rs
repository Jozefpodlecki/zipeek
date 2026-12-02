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

#[cfg(test)]
mod tests {
    use super::*;

    fn snapshot(version: &str) -> (UpdateStatus, ModelOverview) {
        (
            serde_json::from_value(serde_json::json!({"phase":"available","current":"0.1.0","version":version,"notes":null,"received":0,"total":null,"error":null,"ready":false})).unwrap(),
            ModelOverview { packs: vec![], selections: Default::default(), ai_resolution: zipeek_services::maintenance::AiModelResolution::Missing },
        )
    }

    #[test]
    fn later_dismisses_only_the_seen_version_without_clearing_availability() {
        let (update, models) = snapshot("0.2.0");
        let state = Rc::new(MaintenanceState::default()).reduce(Action::Snapshot(update, models));
        let state = state.reduce(Action::Later);
        assert_eq!(state.hidden_version.as_deref(), Some("0.2.0"));
        assert_eq!(
            state.update.as_ref().unwrap().version.as_deref(),
            Some("0.2.0")
        );
        let (update, models) = snapshot("0.3.0");
        let state = state.reduce(Action::Snapshot(update, models));
        assert_ne!(state.hidden_version, state.update.as_ref().unwrap().version);
    }

    #[test]
    fn successful_poll_does_not_erase_an_action_failure() {
        let state = Rc::new(MaintenanceState::default())
            .reduce(Action::End(Some("Could not select model".into())));
        let (update, models) = snapshot("0.2.0");
        let state = state.reduce(Action::PollFailed("offline".into()));
        assert_eq!(state.poll_error.as_deref(), Some("offline"));
        let state = state.reduce(Action::Snapshot(update, models));
        assert!(state.poll_error.is_none());
        assert_eq!(
            state.action_error.as_deref(),
            Some("Could not select model")
        );
        let state = state.reduce(Action::Begin(MaintenanceAction::Check));
        assert!(state.action_error.is_none());
    }

    #[test]
    fn installation_keeps_the_ui_locked_after_command_acknowledgement() {
        let state = Rc::new(MaintenanceState::default())
            .reduce(Action::Begin(MaintenanceAction::InstallUpdate));
        let state = state.reduce(Action::End(None));
        assert_eq!(state.pending, Some(MaintenanceAction::InstallUpdate));
        let (mut update, models) = snapshot("0.2.0");
        update.phase = UpdatePhase::Preparing;
        let state = state.reduce(Action::Snapshot(update.clone(), models.clone()));
        assert_eq!(state.pending, Some(MaintenanceAction::InstallUpdate));
        update.phase = UpdatePhase::Failed;
        let state = state.reduce(Action::Snapshot(update, models));
        assert!(state.pending.is_none());
    }

    #[test]
    fn model_read_failure_does_not_hide_update_status() {
        let (update, _) = snapshot("0.2.0");
        let state = Rc::new(MaintenanceState::default())
            .reduce(Action::PollFailed("Invalid model selection file".into()));
        let state = state.reduce(Action::Update(update));
        assert_eq!(
            state.update.as_ref().unwrap().version.as_deref(),
            Some("0.2.0")
        );
        assert!(state.poll_error.is_some());
        assert!(state.models.is_none());
    }
}
