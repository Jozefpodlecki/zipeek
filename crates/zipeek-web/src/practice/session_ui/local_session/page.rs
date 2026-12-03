
use crate::platform::browser::use_browser_document;
use crate::platform::storage::use_local_storage;
use crate::platform::service_hooks::use_native_database;
use std::rc::Rc;

use yew::prelude::*;

use crate::practice::session_hooks::use_practice_session_store;


use super::{
    LocalPracticeSessionProps, actions, content, generation_hook, history, layout,
    progress::{self, HanziCompletionPreview},
    restore,
    state::{SessionAction, SessionState},
};

fn next_retry_revision(current: u32) -> u32 {
    current.wrapping_add(1)
}

#[derive(Clone, Default, PartialEq, Eq)]
struct RetryState {
    history: u32,
    restore: u32,
}

enum RetryAction {
    History,
    Restore,
}

impl Reducible for RetryState {
    type Action = RetryAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let mut next = (*self).clone();
        match action {
            RetryAction::History => next.history = next_retry_revision(next.history),
            RetryAction::Restore => next.restore = next_retry_revision(next.restore),
        }
        Rc::new(next)
    }
}


#[function_component(LocalPracticeSessionPage)]
pub(super) fn local_practice_session_page(props: &LocalPracticeSessionProps) -> Html {
    let cap_document = use_browser_document();
    let cap_local_storage = use_local_storage();
    let cap_native_database = use_native_database();
    let storage = cap_local_storage.clone();
    let store = use_practice_session_store();
    let session = use_reducer_eq(SessionState::default);
    let hanzi_ready_preview = use_state(|| None::<HanziCompletionPreview>);
    let retries = use_reducer_eq(RetryState::default);

    {
        let session = session.clone();
        let store = store.clone();
        use_effect_with((props.id.clone(), retries.restore), move |(id, _)| {
            let result = restore::restore_session(&store, id);
            session.dispatch(SessionAction::Replace(Some(result)));
        });
    }

    let history_result = history::use_history_finalization(
        session.clone(),
        retries.history,
        storage.clone(),
        cap_document.clone(),
        cap_native_database.clone(),
        store.clone(),
    );
    let generation_epoch =
        generation_hook::use_exercise_generation(session.clone(), props.id.clone());
    let retry_restore = {
        let retries = retries.clone();
        let session = session.clone();
        let generation_epoch = generation_epoch.clone();
        Callback::from(move |_: MouseEvent| {
            let mut epoch = generation_epoch.borrow_mut();
            *epoch = epoch.wrapping_add(1);
            session.dispatch(SessionAction::Replace(None));
            retries.dispatch(RetryAction::Restore);
        })
    };
    let retry_history = {
        let retries = retries.clone();
        Callback::from(move |_: MouseEvent| {
            retries.dispatch(RetryAction::History);
        })
    };

    let on_finish_endless = actions::finish_endless(session.clone(), store.clone());
    let content = content::render_content(
        &session,
        &store,
        &hanzi_ready_preview,
        &*history_result,
        &retry_history,
        &retry_restore,
    );

    let progress =
        progress::session_progress(&session.snapshot, (*hanzi_ready_preview).as_ref());

    layout::render_session_layout(&session.snapshot, progress, content, on_finish_endless)
}
