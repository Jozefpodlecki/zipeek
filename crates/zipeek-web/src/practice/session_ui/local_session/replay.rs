use std::{cell::Cell, rc::Rc};

use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;

use crate::app::{Route, use_required_navigator};
use zipeek_application::practice::session::PracticeSession;
use crate::practice::session_controller::{SessionLaunchError, use_session_replayer};
use zipeek_application::practice::session::PracticeSessionId;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ReplayState {
    Unavailable,
    Ready,
    Launching,
    Failed,
}

#[derive(Clone)]
struct ReplayTicket(Rc<PracticeSession>);

impl PartialEq for ReplayTicket {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

#[derive(Default)]
enum ReplayLifecycle {
    #[default]
    Ready,
    Launching(ReplayTicket),
    Failed,
    Succeeded,
}

enum ReplayAction {
    Start(ReplayTicket),
    Finished(ReplayTicket, Result<PracticeSessionId, SessionLaunchError>),
}

impl Reducible for ReplayLifecycle {
    type Action = ReplayAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let next = match action {
            ReplayAction::Start(ticket) if matches!(&*self, Self::Ready | Self::Failed) => {
                Self::Launching(ticket)
            }
            ReplayAction::Finished(ticket, result)
                if matches!(&*self, Self::Launching(current) if *current == ticket) =>
            {
                if result.is_ok() {
                    Self::Succeeded
                } else {
                    Self::Failed
                }
            }
            _ => return self,
        };
        Rc::new(next)
    }
}

#[derive(Clone, PartialEq)]
pub struct ReplayControl {
    state: ReplayState,
    command: Callback<()>,
}

impl ReplayControl {
    pub fn state(&self) -> ReplayState {
        self.state
    }

    pub fn replay(&self) {
        self.command.emit(());
    }
}

#[hook]
pub fn use_replay(saved: Option<Rc<PracticeSession>>, history_ready: bool) -> ReplayControl {
    let replayer = use_session_replayer();
    let navigator = use_required_navigator();
    let lifecycle = use_reducer(ReplayLifecycle::default);
    let pending = match &*lifecycle {
        ReplayLifecycle::Launching(ticket) => Some(ticket.clone()),
        _ => None,
    };
    {
        let lifecycle = lifecycle.clone();
        use_effect_with(pending, move |pending| {
            let active = Rc::new(Cell::new(true));
            if let Some(ticket) = (*pending).clone() {
                let active = active.clone();
                spawn_local(async move {
                    let result = replayer.replay(&ticket.0).await;
                    if !active.get() {
                        return;
                    }
                    let id = result.as_ref().ok().cloned();
                    if let Err(error) = &result {
                        log::warn!("Practice replay failed: {error}");
                    }
                    lifecycle.dispatch(ReplayAction::Finished(ticket, result));
                    if let Some(id) = id {
                        navigator.replace(&Route::LocalPracticeSession { id: id.into() });
                    }
                });
            }
            move || active.set(false)
        });
    }
    let available = history_ready && saved.as_ref().is_some_and(|session| session.is_completed());
    let state = match &*lifecycle {
        ReplayLifecycle::Launching(_) | ReplayLifecycle::Succeeded => ReplayState::Launching,
        _ if !available => ReplayState::Unavailable,
        ReplayLifecycle::Ready => ReplayState::Ready,
        ReplayLifecycle::Failed => ReplayState::Failed,
    };
    let command = Callback::from(move |()| {
        if available {
            if let Some(saved) = saved.clone() {
                lifecycle.dispatch(ReplayAction::Start(ReplayTicket(saved)));
            }
        }
    });
    ReplayControl { state, command }
}
