use std::rc::Rc;

use gloo::events::EventListener;
use yew::prelude::*;

use crate::services::practice_session_store::inventory::PracticeSessionInventory;
use crate::services::{
    notifications::Revision,
    practice_session_store::{PracticeSessionError, PracticeSessionStore},
};

use super::use_app_environment;

#[hook]
pub(crate) fn use_practice_session_store() -> PracticeSessionStore {
    use_app_environment().practice_sessions
}

pub(crate) struct PracticeInventory {
    pub result: Rc<Result<PracticeSessionInventory, PracticeSessionError>>,
    pub revision: u64,
    pub refresh: Callback<()>,
}

#[hook]
pub(crate) fn use_practice_session_inventory() -> PracticeInventory {
    let environment = use_app_environment();
    let store = environment.practice_sessions.clone();
    let revision = use_reducer_eq(Revision::default);
    {
        let revision = revision.clone();
        let notifications = environment.notifications.sessions.clone();
        let window = environment.window.clone();
        use_effect_with((), move |_| {
            let current = revision.clone();
            let subscription = notifications.subscribe(move || current.dispatch(()));
            let external = EventListener::new(&window, "storage", move |_| revision.dispatch(()));
            move || drop((subscription, external))
        });
    }
    let result = use_memo((store, revision.0), |(store, _)| {
        store.recoverable_sessions()
    });
    let refresh = {
        let revision = revision.clone();
        Callback::from(move |()| revision.dispatch(()))
    };
    PracticeInventory {
        result,
        revision: revision.0,
        refresh,
    }
}
