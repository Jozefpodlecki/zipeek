use std::rc::Rc;

use yew::prelude::*;

use crate::practice::session_store::inventory::PracticeSessionInventory;
use crate::shared::notifications::service::Revision;
use crate::practice::session_store::PracticeSessionError;
use crate::practice::session_store::PracticeSessionStore;

use crate::app::hooks::use_app_environment;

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
        use_effect_with((), move |_| {
            let current = revision.clone();
            let subscription = notifications.subscribe(move || current.dispatch(()));
            move || drop(subscription)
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

use crate::practice::profiles::PracticeProfilesStore;

#[hook]
pub(super) fn use_practice_profiles_store() -> PracticeProfilesStore {
    use_app_environment().practice_profiles
}
