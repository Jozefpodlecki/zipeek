use super::super::auto_continue::ContinuationAllowed;
use super::contextual_images;
use std::{cell::Cell, rc::Rc};
use zipeek_application::practice::session::SessionStateError;

use wasm_bindgen_futures::spawn_local;

use yew::prelude::*;

use crate::app::*;
use crate::platform::service_hooks::use_database_service;
use crate::practice::session_hooks::use_practice_session_store;
use crate::practice::session_store::PracticeSessionError;
use crate::practice::session_ui::session_unavailable::SessionUnavailable;
use zipeek_plugin_web::contexts::dictionary::use_dictionary;
use zipeek_plugin_web::contexts::notifications::use_notification_bus;

use super::content::*;
use super::controls::SessionControls;
use super::layout::SessionLayout;
use super::lifecycle::*;
use super::replay::use_replay;
use super::transition::ExerciseTransition;
use super::{
    LocalPracticeSessionProps, actions, generation_hook, history,
    progress::{self, CompletionPreview},
    state::*,
};

#[function_component(LocalPracticeSessionPage)]
pub fn local_practice_session_page(props: &LocalPracticeSessionProps) -> Html {
    let database = use_database_service();
    let catalogue = use_dictionary()
        .database()
        .expect("Ready dictionary required");
    let store = use_practice_session_store();
    {
        let store = store.clone();
        use_effect_with(props.id.clone(), move |_| {
            move || {
                let release = store.release_session();
                spawn_local(async move {
                    if let Err(error) = release.await {
                        log::error!("Cannot release suspended practice session: {error}");
                    }
                });
            }
        });
    }
    let session = use_reducer_eq(SessionState::default);
    let ready_preview = use_state(|| None::<CompletionPreview>);
    let history_retry = use_state_eq(|| 0_u32);
    let restore_retry = use_state_eq(|| 0_u32);
    let bus = use_notification_bus();
    let external_sessions = bus.external_sessions;
    let learning_notifications = bus.learning;

    {
        let session = session.clone();
        let store = store.clone();
        let id = props.id.clone();
        let catalogue = catalogue.clone();
        use_effect_with((session.clone(), catalogue), move |(state, catalogue)| {
            let subscription = if let Some(Ok(saved)) = &state.snapshot {
                let identity = state.operation(saved);
                let catalogue = catalogue.clone();
                Some(external_sessions.subscribe(move || {
                    let result = store.load(&id).and_then(|saved| {
                        if !saved.is_completed() {
                            if let Some(code) = unavailable_session_exercise(&catalogue, &saved) {
                                return Err(PracticeSessionError::UnregisteredExercise(code.to_owned()));
                            }
                            saved.validate_catalogue_configurations(catalogue.exercise_definitions())?;
                            zipeek_application::practice::session::SessionRequirements::for_saved_session(&saved, catalogue.exercise_definitions())
                                .map_err(|error| PracticeSessionError::CatalogueRequirements(error.to_string()))?;
                        }
                        Ok(saved)
                    });
                    session.dispatch(SessionAction::Observed {
                        identity: identity.clone(),
                        result,
                    });
                }))
            } else {
                None
            };
            move || drop(subscription)
        });
    }

    {
        let session = session.clone();
        let store = store.clone();
        use_effect_with(
            (props.id.clone(), *restore_retry, catalogue),
            move |(id, epoch, catalogue)| {
                let catalogue = catalogue.clone();
                let id = id.clone();
                let epoch = *epoch;
                let active = Rc::new(Cell::new(true));
                let active_for_result = active.clone();
                session.dispatch(SessionAction::BeginRestore(epoch));
                spawn_local(async move {
                    match store.restore(&id, &catalogue).await {
                        Ok((saved, lease)) if !active_for_result.get() => {
                            if let Err(error) = store.release_lease(lease).await {
                                log::error!(
                                    "Cannot release abandoned practice restoration: {error}"
                                );
                            }
                            drop(saved);
                        }
                        result if active_for_result.get() => {
                            session.dispatch(SessionAction::Restored {
                                epoch,
                                result: result.map(|(saved, _)| saved),
                            });
                        }
                        _ => {}
                    }
                });
                move || active.set(false)
            },
        );
    }

    let history_result = history::use_history_finalization(
        session.clone(),
        *history_retry,
        database.clone(),
        store.clone(),
    );
    let generation_epoch =
        generation_hook::use_exercise_generation(session.clone(), props.id.clone());
    let contextual_images = contextual_images::use_contextual_images(&session);
    let retry_restore = {
        let restore_retry = restore_retry.clone();
        let session = session.clone();
        let generation_epoch = generation_epoch.clone();
        Callback::from(move |_: MouseEvent| {
            let mut epoch = generation_epoch.borrow_mut();
            *epoch = epoch.wrapping_add(1);
            let next = (*restore_retry).wrapping_add(1);
            session.dispatch(SessionAction::BeginRestore(next));
            restore_retry.set(next);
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
    let exit_pending = use_state_eq(|| false);
    let on_exit_pending = {
        let exit_pending = exit_pending.clone();
        Callback::from(move |value: bool| exit_pending.set(value))
    };
    let exit_error = use_state(|| None::<PracticeSessionError>);
    let navigator = use_required_navigator();
    let on_pause = {
        let navigator = navigator.clone();
        let store = store.clone();
        let exit_error = exit_error.clone();
        Callback::from(move |_: MouseEvent| {
            let navigator = navigator.clone();
            let release = store.release_session();
            let exit_error = exit_error.clone();
            spawn_local(async move {
                match release.await {
                    Ok(()) => navigator.push(&Route::PracticeSetup),
                    Err(error) => exit_error.set(Some(error)),
                }
            });
        })
    };
    let mounted = use_mut_ref(|| true);
    {
        let mounted = mounted.clone();
        use_effect_with((), move |_| {
            *mounted.borrow_mut() = true;
            move || *mounted.borrow_mut() = false
        });
    }
    let on_discard = {
        let store = store.clone();
        let session = session.clone();
        let exit_error = exit_error.clone();
        let database = database.clone();
        let learning_notifications = learning_notifications.clone();
        Callback::from(move |()| {
            let Some(Ok(current)) = &session.snapshot else {
                return;
            };
            let current = current.clone();
            let store = store.clone();
            let navigator = navigator.clone();
            let exit_error = exit_error.clone();
            let mounted = mounted.clone();
            let session = session.clone();
            let identity = session.operation(&current);
            let database = database.clone();
            let learning_notifications = learning_notifications.clone();
            spawn_local(async move {
                let result = store
                    .discard_with_history(&current, database, &learning_notifications)
                    .await;
                if !*mounted.borrow() {
                    return;
                }
                match result {
                    Ok(()) => navigator.push(&Route::PracticeSetup),
                    Err(PracticeSessionError::State(SessionStateError::OutOfDate)) => {
                        let result = store.load(current.id.as_str());
                        session.dispatch(SessionAction::Applied { identity, result });
                        exit_error.set(Some(PracticeSessionError::State(
                            SessionStateError::OutOfDate,
                        )));
                    }
                    Err(error) => exit_error.set(Some(error)),
                }
            });
        })
    };
    let on_finish_endless = actions::finish_endless(session.clone(), store.clone());
    let replay = use_replay(
        desired.as_ref().clone(),
        matches!(&*history_result, Some(Ok(_))),
    );
    let completion = CompletionFeedback {
        replay,
        result: (*history_result).clone(),
        retry: retry_history.clone(),
    };
    let presentation = lifecycle.presentation(desired.as_ref().as_deref());
    let showing_summary = presentation
        .as_ref()
        .is_some_and(|view| view.saved.is_completed());
    let step_id = presentation
        .as_ref()
        .and_then(|view| view.saved.current_step())
        .map(|step| step.id.clone())
        .unwrap_or_default();
    let content = if let Some(view) = presentation {
        let commands = actions::step_callbacks(session.clone(), store.clone(), step_id.clone());
        let on_ready_change = {
            let ready_preview = ready_preview.clone();
            let step_id = step_id.clone();
            Callback::from(move |ready| {
                let next = Some(CompletionPreview {
                    step_id: step_id.clone(),
                    ready,
                });
                if *ready_preview != next {
                    ready_preview.set(next);
                }
            })
        };
        let actions = ExerciseActions {
            on_outcome: commands.on_outcome,
            on_retry: commands.on_retry,
            on_ready_change,
        };
        let key = view.key();
        let contextual_image = view
            .saved
            .current_step()
            .and_then(|step| contextual_images.ready_for(step));
        html! {
            <SessionContent
                {key}
                saved={view.saved}
                prepared={view.prepared}
                {contextual_image}
                {actions}
                {completion}
            />
        }
    } else {
        match &session.snapshot {
            Some(Err(error)) => {
                html! { <SessionUnavailable error={error.clone()} on_retry={retry_restore} /> }
            }
            _ if failure.is_some() => Html::default(),
            _ => html! { <SessionRestoring /> },
        }
    };
    let progress = progress::session_progress(&session.snapshot, (*ready_preview).as_ref());
    let vocabulary = desired
        .as_ref()
        .as_deref()
        .filter(|saved| !saved.is_completed())
        .map(|saved| saved.vocabulary.query());
    let controls = desired
        .as_ref()
        .as_deref()
        .is_some_and(|saved| !saved.is_completed());
    let can_finish = desired.as_ref().as_deref().is_some_and(|saved| {
        saved.session_mode.is_endless() && saved.current > 0 && !saved.is_completed()
    });
    let error = exit_error
        .as_ref()
        .map(|error| AttrValue::from(error.to_string()));
    let history_error = match &*history_result {
        Some(Err(error)) if controls => Some(AttrValue::from(error.clone())),
        _ => None,
    };
    html! {
        <SessionLayout
            {progress}
            {vocabulary}
            {state}
            {showing_summary}
        >
            if controls {
                <SessionControls
                    {on_exit_pending}
                    {on_pause}
                    {on_discard}
                    {on_finish_endless}
                    {can_finish}
                    {error}
                    {history_error}
                    on_retry_history={retry_history}
                />
            }
            <ContextProvider<ContinuationAllowed> context={ContinuationAllowed(!*exit_pending && state.allows_interaction())}>
            <ExerciseTransition
                {state}
                {exchange}
                step_id={step_id}
                {on_exchange}
                {on_complete}
            >
                {content}
            </ExerciseTransition>
            </ContextProvider<ContinuationAllowed>>
            if let Some(failure) = failure {
                <PreparationFailureView
                    failure={failure.clone()}
                    on_retry={retry_preparation}
                />
            }
        </SessionLayout>
    }
}
