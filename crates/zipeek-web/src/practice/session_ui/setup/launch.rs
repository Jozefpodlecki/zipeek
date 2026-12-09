use std::{cell::Cell, rc::Rc};

use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;

use crate::practice::session_controller::{
    SessionLaunchError, SessionLaunchSpec, use_session_launcher,
};
use zipeek_application::practice::session::PracticeSessionId;

#[derive(Clone)]
struct LaunchTicket(Rc<SessionLaunchSpec>);

impl PartialEq for LaunchTicket {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

#[derive(Default)]
enum LaunchState {
    #[default]
    Ready,
    Launching(LaunchTicket),
    Failed(SessionLaunchError),
    Succeeded,
}

enum LaunchAction {
    Start(Result<SessionLaunchSpec, SessionLaunchError>),
    Finished(LaunchTicket, Result<PracticeSessionId, SessionLaunchError>),
    ClearFailure,
}

impl Reducible for LaunchState {
    type Action = LaunchAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let next = match action {
            LaunchAction::Start(result) if matches!(&*self, Self::Ready | Self::Failed(_)) => {
                match result {
                    Ok(spec) => Self::Launching(LaunchTicket(Rc::new(spec))),
                    Err(error) => Self::Failed(error),
                }
            }
            LaunchAction::Finished(ticket, result)
                if matches!(&*self, Self::Launching(current) if *current == ticket) =>
            {
                match result {
                    Ok(_) => Self::Succeeded,
                    Err(error) => Self::Failed(error),
                }
            }
            LaunchAction::ClearFailure if matches!(&*self, Self::Failed(_)) => Self::Ready,
            _ => return self,
        };
        Rc::new(next)
    }
}

#[derive(Clone)]
pub struct LaunchControl(UseReducerHandle<LaunchState>);

impl LaunchControl {
    pub fn busy(&self) -> bool {
        matches!(&*self.0, LaunchState::Launching(_) | LaunchState::Succeeded)
    }

    pub fn error(&self) -> Option<String> {
        match &*self.0 {
            LaunchState::Failed(error) => Some(error.to_string()),
            _ => None,
        }
    }

    pub fn start(&self, spec: Result<SessionLaunchSpec, SessionLaunchError>) {
        self.0.dispatch(LaunchAction::Start(spec));
    }

    pub fn clear_failure(&self) {
        self.0.dispatch(LaunchAction::ClearFailure);
    }
}

#[hook]
pub fn use_launch(on_ready: Callback<PracticeSessionId>) -> LaunchControl {
    let launcher = use_session_launcher();
    let state = use_reducer(LaunchState::default);
    let pending = match &*state {
        LaunchState::Launching(ticket) => Some(ticket.clone()),
        _ => None,
    };
    {
        let state = state.clone();
        use_effect_with(pending, move |pending| {
            let active = Rc::new(Cell::new(true));
            if let Some(ticket) = (*pending).clone() {
                let active = active.clone();
                spawn_local(async move {
                    let result = launcher.launch(&ticket.0).await;
                    if !active.get() {
                        return;
                    }
                    let id = result.as_ref().ok().cloned();
                    if let Err(error) = &result {
                        log::error!("Could not create Practice session: {error}");
                    }
                    state.dispatch(LaunchAction::Finished(ticket, result));
                    if let Some(id) = id {
                        on_ready.emit(id);
                    }
                });
            }
            move || active.set(false)
        });
    }
    LaunchControl(state)
}
