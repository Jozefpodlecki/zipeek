use std::rc::Rc;

use yew::prelude::*;

use crate::app::{Route, use_required_navigator};
use crate::platform::service_hooks::use_database_service;
use crate::platform::storage::use_local_storage;
use crate::practice::session_hooks::use_practice_session_store;
use crate::practice::session_store::PracticeSessionError;
use crate::practice::session_ui::session_overview::session_timeline;
use crate::practice::session_ui::session_unavailable::SessionUnavailable;

use super::content::{
    CompletionFeedback, ExerciseActions, PreparationFailureView, SessionContent, SessionRestoring,
};
use super::controls::SessionControls;
use super::layout::SessionLayout;
use super::replay::use_replay;
use super::lifecycle::{LifecycleAction, TransitionState, use_exercise_lifecycle};
use super::transition::ExerciseTransition;
use super::{
    LocalPracticeSessionProps, actions, generation_hook, history,
    progress::{self, HanziCompletionPreview},
    restore,
    state::{SessionAction, SessionState},
};

#[function_component(LocalPracticeSessionPage)]
pub fn local_practice_session_page(props: &LocalPracticeSessionProps) -> Html {
    let storage = use_local_storage();
    let database = use_database_service();
    let store = use_practice_session_store();
    let session = use_reducer_eq(SessionState::default);
    let hanzi_ready_preview = use_state(|| None::<HanziCompletionPreview>);
    let history_retry = use_state_eq(|| 0_u32);
    let restore_retry = use_state_eq(|| 0_u32);

    {
        let session = session.clone();
        let store = store.clone();
        use_effect_with((props.id.clone(), *restore_retry), move |(id, _)| {
            let result = restore::restore_session(&store, id);
            session.dispatch(SessionAction::Replace(Some(result)));
        });
    }

    let history_result = history::use_history_finalization(
        session.clone(),
        *history_retry,
        storage.clone(),
        database,
        store.clone(),
    );
    let generation_epoch =
        generation_hook::use_exercise_generation(session.clone(), props.id.clone());
    let retry_restore = {
        let restore_retry = restore_retry.clone();
        let session = session.clone();
        let generation_epoch = generation_epoch.clone();
        Callback::from(move |_: MouseEvent| {
            let mut epoch = generation_epoch.borrow_mut();
            *epoch = epoch.wrapping_add(1);
            session.dispatch(SessionAction::Replace(None));
            restore_retry.set((*restore_retry).wrapping_add(1));
        })
    };
    let retry_history = {
        let history_retry = history_retry.clone();
        Callback::from(move |_: MouseEvent| {
            history_retry.set((*history_retry).wrapping_add(1));
        })
    };

    let desired = use_memo(session.clone(), |session| match &session.snapshot {
        Some(Ok(saved)) => Some(Rc::new(saved.clone())),
        None | Some(Err(_)) => None,
    });
    let lifecycle = use_exercise_lifecycle(desired.as_ref().clone());
    let state = match &session.snapshot {
        None => TransitionState::Restoring,
        Some(Err(_)) => TransitionState::Unavailable,
        Some(Ok(saved)) => lifecycle.state(saved),
    };
    let exchange = if state == TransitionState::Exchanging {
        lifecycle.exchange()
    } else {
        None
    };
    let failure = if state == TransitionState::Failed {
        lifecycle.failure()
    } else {
        None
    };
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
    let replay = use_replay(desired.as_ref().clone(), matches!(&*history_result, Some(Ok(_))));
    let completion = CompletionFeedback {
        replay,
        result: (*history_result).clone(),
        retry: retry_history,
    };
    let presentation = lifecycle.presentation(desired.as_ref().as_deref());
    let showing_summary = presentation.as_ref().is_some_and(|view| view.saved.is_completed());
    let step_id = presentation
        .as_ref()
        .and_then(|view| view.saved.current_step())
        .map(|step| step.id.clone())
        .unwrap_or_default();
    let content = if let Some(view) = presentation {
        let commands = actions::step_callbacks(session.clone(), store.clone(), step_id.clone());
        let on_ready_change = {
            let hanzi_ready_preview = hanzi_ready_preview.clone();
            let step_id = step_id.clone();
            Callback::from(move |ready| {
                let next = Some(HanziCompletionPreview {
                    step_id: step_id.clone(),
                    ready,
                });
                if *hanzi_ready_preview != next {
                    hanzi_ready_preview.set(next);
                }
            })
        };
        let actions = ExerciseActions {
            on_outcome: commands.on_outcome,
            on_retry: commands.on_retry,
            on_ready_change,
        };
        let key = view.key();
        html! {
            <SessionContent
                {key}
                saved={view.saved}
                prepared={view.prepared}
                {actions}
                {completion}
            />
        }
    } else {
        match &session.snapshot {
            Some(Err(error)) => html! { <SessionUnavailable error={error.clone()} on_retry={retry_restore} /> },
            _ if failure.is_some() => Html::default(),
            _ => html! { <SessionRestoring /> },
        }
    };
    let progress = progress::session_progress(&session.snapshot, (*hanzi_ready_preview).as_ref());
    let vocabulary = desired
        .as_ref()
        .as_deref()
        .filter(|saved| !saved.is_completed())
        .map(|saved| {
            saved.vocabulary.iter()
                .map(|(key, value)| (key.clone(), value.clone()))
                .collect()
        });
    let controls = desired.as_ref().as_deref().is_some_and(|saved| !saved.is_completed());
    let can_finish = desired.as_ref().as_deref().is_some_and(|saved| {
        saved.session_mode.is_endless() && saved.current > 0 && !saved.is_completed()
    });
    let timeline = desired.as_ref().as_deref().map(session_timeline).unwrap_or_default();
    let error = exit_error
        .as_ref()
        .map(|_| AttrValue::from("Could not exit the session. Try again."));
    html! {
        <SessionLayout {progress} {vocabulary} {state} {showing_summary}>
            if controls {
                <SessionControls {on_pause} {on_discard} {on_finish_endless} {can_finish} {timeline} {error} />
            }
            <ExerciseTransition
                {state}
                {exchange}
                step_id={step_id}
                {on_exchange}
                {on_complete}
            >
                {content}
            </ExerciseTransition>
            if let Some(failure) = failure {
                <PreparationFailureView failure={failure.clone()} on_retry={retry_preparation} />
            }
        </SessionLayout>
    }
}
