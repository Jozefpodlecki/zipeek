use crate::platform::service_hooks::use_database_service;
use crate::platform::storage::use_local_storage;
use std::rc::Rc;
use crate::app::{Route, use_required_navigator};
use crate::practice::session_store::PracticeSessionError;
use crate::practice::session_ui::session_unavailable::SessionUnavailable;
use super::content::{CompletionFeedback, ExerciseActions, PreparationFailureView, SessionContent, SessionRestoring};
use super::controls::SessionControls;
use super::layout::SessionLayout;
use super::lifecycle::{LifecycleAction, use_exercise_lifecycle};
use super::transition::ExerciseTransition;

use yew::prelude::*;

use crate::practice::session_hooks::use_practice_session_store;

use super::{
    LocalPracticeSessionProps, actions, generation_hook, history,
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
pub fn local_practice_session_page(props: &LocalPracticeSessionProps) -> Html {
    let cap_local_storage = use_local_storage();
    let cap_database_service = use_database_service();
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
        cap_database_service.clone(),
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

    let desired = match &session.snapshot {
        Some(Ok(saved)) => Some(saved.clone()),
        None | Some(Err(_)) => None,
    };
    let lifecycle = use_exercise_lifecycle(desired.clone());
    let state = lifecycle.state(desired.as_ref());
    let on_exchange = {
        let lifecycle = lifecycle.clone();
        Callback::from(move |ticket| lifecycle.dispatch(LifecycleAction::Exchange(ticket)))
    };
    let on_complete = {
        let lifecycle = lifecycle.clone();
        Callback::from(move |ticket| lifecycle.dispatch(LifecycleAction::Complete(ticket)))
    };
    let retry_preparation = {
        let lifecycle = lifecycle.clone();
        Callback::from(move |_: MouseEvent| lifecycle.dispatch(LifecycleAction::Retry))
    };
    let exit_error = use_state(|| None::<PracticeSessionError>);
    let navigator = use_required_navigator();
    let on_pause = {
        let navigator = navigator.clone();
        Callback::from(move |_: MouseEvent| navigator.push(&Route::PracticeSetup))
    };
    let on_discard = {
        let store = store.clone();
        let id = props.id.clone();
        let exit_error = exit_error.clone();
        Callback::from(move |()| match store.discard(&id) {
            Ok(()) => navigator.push(&Route::PracticeSetup),
            Err(error) => exit_error.set(Some(error)),
        })
    };
    let on_finish_endless = actions::finish_endless(session.clone(), store.clone());
    let completion = CompletionFeedback { result: (*history_result).clone(), retry: retry_history };
    let presentation = lifecycle.presentation(desired.as_ref());
    let step_id = presentation.as_ref().and_then(|view| view.saved.current_step()).map(|step| step.id.clone()).unwrap_or_default();
    let content = if let Some(view) = presentation {
        let step = view.saved.current_step();
        let commands = actions::step_callbacks(session.clone(), store.clone(), step.map(|step| step.id.clone()).unwrap_or_default());
        let on_ready_change = {
            let hanzi_ready_preview = hanzi_ready_preview.clone();
            let step_id = step_id.clone();
            Callback::from(move |ready| {
                let next = Some(HanziCompletionPreview { step_id: step_id.clone(), ready });
                if *hanzi_ready_preview != next { hanzi_ready_preview.set(next); }
            })
        };
        let actions = ExerciseActions { on_outcome: commands.on_outcome, on_retry: commands.on_retry, on_ready_change };
        let key = view.key();
        html! {
            <SessionContent
                {key}
                saved={view.saved}
                prepared={view.prepared}
                {actions}
                {completion}
                {on_finish_endless}
            />
        }
    } else {
        match &session.snapshot {
            Some(Err(error)) => html! { <SessionUnavailable error={error.clone()} on_retry={retry_restore} /> },
            _ if lifecycle.failure().is_some() => Html::default(),
            _ => html! { <SessionRestoring /> },
        }
    };
    let progress = progress::session_progress(&session.snapshot, (*hanzi_ready_preview).as_ref());
    let vocabulary = desired.as_ref().filter(|saved| !saved.is_completed()).map(|saved| saved.vocabulary.clone().into_iter().collect());
    let controls = desired.as_ref().is_some_and(|saved| !saved.is_completed());
    let error = exit_error.as_ref().map(|_| AttrValue::from("Could not exit the session. Try again."));
    html! {
        <SessionLayout {progress} {vocabulary} state={state.as_str()}>
            if controls {
                <SessionControls {on_pause} {on_discard} {error} />
            }
            <ExerciseTransition
                {state}
                exchange={lifecycle.exchange()}
                step_id={step_id}
                {on_exchange}
                {on_complete}
            >
                {content}
            </ExerciseTransition>
            if let Some(failure) = lifecycle.failure() {
                <PreparationFailureView failure={failure.clone()} on_retry={retry_preparation} />
            }
        </SessionLayout>
    }
}
