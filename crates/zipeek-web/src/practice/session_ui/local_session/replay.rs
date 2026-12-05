use std::rc::Rc;

use futures::future::{AbortHandle, Abortable};
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;

use crate::app::{Route, use_required_navigator};
use crate::practice::PracticeSession;
use crate::practice::session_controller::use_session_controller;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ReplayState {
    Unavailable,
    Ready,
    Launching,
    Failed,
}

#[derive(Clone, PartialEq)]
pub struct ReplayControl {
    pub state: ReplayState,
    pub on_replay: Callback<MouseEvent>,
}

#[hook]
pub fn use_replay(saved: Option<Rc<PracticeSession>>, history_ready: bool) -> ReplayControl {
    let controller = use_session_controller();
    let navigator = use_required_navigator();
    let state = use_state_eq(|| ReplayState::Ready);
    let pending = use_mut_ref(|| None::<AbortHandle>);
    {
        let pending = pending.clone();
        use_effect_with((), move |_| {
            move || {
                if let Some(handle) = pending.borrow_mut().take() {
                    handle.abort();
                }
            }
        });
    }
    let available = history_ready && saved.as_ref().is_some_and(|session| session.is_completed());
    let on_replay = {
        let pending = pending.clone();
        let state = state.clone();
        Callback::from(move |_: MouseEvent| {
            if !available || pending.borrow().is_some() {
                return;
            }
            let Some(saved) = saved.clone() else {
                return;
            };
            let (handle, registration) = AbortHandle::new_pair();
            *pending.borrow_mut() = Some(handle);
            state.set(ReplayState::Launching);
            let controller = controller.clone();
            let navigator = navigator.clone();
            let pending = pending.clone();
            let state = state.clone();
            spawn_local(async move {
                let outcome = Abortable::new(controller.replay(&saved), registration).await;
                if pending.borrow_mut().take().is_none() {
                    return;
                }
                match outcome {
                    Ok(Ok(id)) => navigator.replace(&Route::LocalPracticeSession { id }),
                    Ok(Err(error)) => {
                        log::warn!("Practice replay failed: {error}");
                        state.set(ReplayState::Failed);
                    }
                    Err(_) => state.set(ReplayState::Ready),
                }
            });
        })
    };
    ReplayControl {
        state: if available {
            *state
        } else {
            ReplayState::Unavailable
        },
        on_replay,
    }
}
