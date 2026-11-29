use crate::pages::practice::session_unavailable::SessionUnavailable;
use super::{exercise_surface::{ExerciseSurface, ExerciseSurfaceState}, frame::ExerciseFrame};
use crate::services::practice_session_store::ExerciseConfiguration;

use std::{collections::HashMap, rc::Rc};

use wasm_bindgen_futures::spawn_local;

use yew::prelude::*;
use yew_icons::{Icon, IconData};
use yew_router::prelude::Link;

use crate::{
    hooks::{use_app_environment, use_dictionary, use_practice_session_store},
    route::Route,
    services::practice_generated,
    services::practice_session_store::{ExerciseOutcome, ExerciseReadiness},
};

use super::super::creature_progress::CreatureProgress;

use super::{
    LocalPracticeSessionProps, exercise, generation, history, persistence,
    progress::{HanziCompletionPreview, preview_progress},
    restore,
    state::{SessionAction, SessionState},
    summary,
    transition::ExerciseTransition,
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

#[cfg(test)]
mod revision_tests {
    use super::next_retry_revision;

    #[test]
    fn retry_actions_update_only_their_own_revision() {
        use super::{RetryAction, RetryState};
        use std::rc::Rc;
        use yew::Reducible;
        let next = Rc::new(RetryState::default()).reduce(RetryAction::Restore);
        assert_eq!((next.restore, next.history), (1, 0));
        let next = next.reduce(RetryAction::History);
        assert_eq!((next.restore, next.history), (1, 1));
    }

    #[test]
    fn retry_counter_wraps_without_overflow() {
        assert_eq!(next_retry_revision(0), 1);
        assert_eq!(next_retry_revision(u32::MAX), 0);
    }
}

#[function_component(SessionRestoring)]
fn session_restoring() -> Html {
    html! {
        <section
            role="status"
            aria-live="polite"
            data-component="practice-session-restoring"
            class="mx-auto flex max-w-lg flex-col items-center gap-4 rounded-2xl border border-line bg-surface p-8 text-center"
        >
            <span class="loading-spinner" aria-hidden="true" />
            <h2 class="font-semibold">{"Restoring your practice"}</h2>
            <p class="text-sm text-muted">{"Checking your saved session and preparing the next exercise…"}</p>
        </section>
    }
}

#[function_component(LocalPracticeSessionPage)]
pub(super) fn local_practice_session_page(props: &LocalPracticeSessionProps) -> Html {
    let environment = use_app_environment();

    let dictionary = use_dictionary();
    let storage = environment.local_storage.clone();
    let preferences = environment.preferences.clone();
    let store = use_practice_session_store();
    let image = environment.services.image();
    let ai_service = environment.ai.clone();
    let session = use_reducer_eq(SessionState::default);
    let hanzi_ready_preview = use_state(|| None::<HanziCompletionPreview>);
    let retries = use_reducer_eq(RetryState::default);
    let mounted = use_mut_ref(|| true);
    let active_session_id = use_mut_ref(|| props.id.clone());
    let generation_epoch = use_mut_ref(|| 0_u64);
    *active_session_id.borrow_mut() = props.id.clone();
    {
        let mounted = mounted.clone();
        use_effect_with((), move |_| move || *mounted.borrow_mut() = false);
    }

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
        environment.document.clone(),
        environment.services.database(),
        store.clone(),
    );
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
    {
        let state = session.clone();
        let storage = storage.clone();
        let store = store.clone();
        let dictionary = dictionary.clone();
        let image = image.clone();
        let ai_service = ai_service.clone();
        let preferences = preferences.clone();
        let mounted = mounted.clone();
        let active_session_id = active_session_id.clone();
        let generation_epoch = generation_epoch.clone();
        use_effect_with(session.snapshot.clone(), move |snapshot| {
            if let Some(Ok(saved)) = snapshot {
                let already_generating = saved
                    .steps
                    .iter()
                    .any(|step| matches!(&step.readiness, ExerciseReadiness::Generating));
                if !already_generating {
                    if let Some(next) = saved.pending_generation().next() {
                        let mut started = saved.clone();
                        let step_id = next.id.clone();
                        let exercise_id = next.exercise_id.clone();
                        let seed = next.instance_seed;
                        if let Ok(attempt) = started.start_generation(&step_id) {
                            let store = store.clone();
                            if let Err(error) = store.save(&started) {
                                state.dispatch(SessionAction::Replace(Some(Err(error))));
                            } else {
                                state.dispatch(SessionAction::Replace(Some(Ok(started.clone()))));
                                let state = state.clone();
                                let storage = storage.clone();
                                let store = store.clone();
                                let dictionary = dictionary.clone();
                                let image = image.clone();
                                let ai_service = ai_service.clone();
                                let preferences = preferences.clone();
                                let vocabulary = started
                                    .vocabulary
                                    .iter()
                                    .map(|(key, value)| (key.clone(), value.clone()))
                                    .collect::<HashMap<_, _>>();
                                let mounted = mounted.clone();
                                let active_session_id = active_session_id.clone();
                                let generation_epoch = generation_epoch.clone();
                                let revision = {
                                    let mut epoch = generation_epoch.borrow_mut();
                                    *epoch = epoch.wrapping_add(1);
                                    *epoch
                                };
                                spawn_local(async move {
                                    let translation_ordinal = started
                                        .steps
                                        .iter()
                                        .take_while(|step| step.id != step_id)
                                        .filter(|step| step.exercise_id == "sentence-translation")
                                        .count();
                                    let matching_pairs = started
                                        .exercise_configurations
                                        .get("matching")
                                        .and_then(|config| match config {
                                            ExerciseConfiguration::Quiz { pair_count, .. } => {
                                                Some(*pair_count)
                                            }
                                            _ => None,
                                        });
                                    let narrative = started
                                        .exercise_configurations
                                        .get(&exercise_id)
                                        .and_then(|config| match config {
                                            ExerciseConfiguration::Narrative(settings) => {
                                                Some(*settings)
                                            }
                                            _ => None,
                                        })
                                        .unwrap_or_default();
                                    let image_options = started
                                        .exercise_configurations
                                        .get("image-vocabulary")
                                        .and_then(|config| match config {
                                            ExerciseConfiguration::ImageVocabulary(options) => {
                                                Some(*options)
                                            }
                                            _ => None,
                                        })
                                        .unwrap_or_default();
                                    let result = practice_generated::prepare(
                                        practice_generated::GenerationRequest {
                                            exercise_id: &exercise_id,
                                            vocabulary: &vocabulary,
                                            seed,
                                            translation_direction: started.translation_direction(),
                                            translation_ordinal,
                                            matching_pairs,
                                            narrative,
                                            image_options,
                                        },
                                        practice_generated::GenerationServices {
                                            dictionary: &dictionary,
                                            preferences: &preferences,
                                            image: &image,
                                            ai_client: &ai_service,
                                        },
                                    )
                                    .await;
                                    if !*mounted.borrow()
                                        || *generation_epoch.borrow() != revision
                                        || active_session_id.borrow().as_str()
                                            != started.id.as_str()
                                    {
                                        return;
                                    }
                                    let store = store.clone();
                                    if let Some(result) = generation::reconcile_generation(
                                        &store,
                                        &started.id,
                                        &step_id,
                                        attempt,
                                        result,
                                    ) {
                                        state.dispatch(SessionAction::Replace(Some(result)));
                                    }
                                });
                            }
                        }
                    }
                }
            }
        });
    }

    let on_finish_endless = {
        let store = store.clone();
        let session = session.clone();
        Callback::from(move |_: MouseEvent| {
            let Some(Ok(current)) = &session.snapshot else {
                return;
            };
            session.dispatch(SessionAction::Replace(Some(persistence::finish_endless(
                &store, current,
            ))));
        })
    };
    let content = match &session.snapshot {
        None => html! { <SessionRestoring /> },
        Some(Err(error)) => html! {
            <SessionUnavailable error={error.clone()} on_retry={retry_restore.clone()} />
        },
        Some(Ok(saved)) if saved.is_completed() => {
            summary::render(saved, &*history_result, &retry_history)
        }
        Some(Ok(saved)) => {
            let step = saved
                .current_step()
                .expect("incomplete validated session must have an active step");
            let mut query = saved
                .vocabulary
                .iter()
                .map(|(key, value)| (key.clone(), value.clone()))
                .collect::<HashMap<_, _>>();
            query.insert("rounds".to_owned(), "1".to_owned());
            let on_hanzi_ready_change = {
                let hanzi_ready_preview = hanzi_ready_preview.clone();
                let step_id = step.id.clone();
                Callback::from(move |ready: bool| {
                    let next = Some(HanziCompletionPreview {
                        step_id: step_id.clone(),
                        ready,
                    });
                    if *hanzi_ready_preview != next {
                        hanzi_ready_preview.set(next);
                    }
                })
            };
            // Bind the callbacks to the rendered step. An outgoing exercise can
            // finish an async action after the session has already advanced; that
            // must never complete or retry the next step.
            let on_advance = {
                let session = session.clone();
                let store = store.clone();
                let step_id = step.id.clone();
                Callback::from(move |outcome: ExerciseOutcome| {
                    let Some(Ok(current)) = &session.snapshot else {
                        return;
                    };
                    if !persistence::is_current_step(current, &step_id) {
                        return;
                    }
                    session.dispatch(SessionAction::Replace(Some(persistence::complete_step(
                        &store, current, &step_id, outcome,
                    ))));
                })
            };
            let on_retry = {
                let session = session.clone();
                let store = store.clone();
                let step_id = step.id.clone();
                Callback::from(move |_: MouseEvent| {
                    let Some(Ok(current)) = &session.snapshot else {
                        return;
                    };
                    if !persistence::is_current_step(current, &step_id) {
                        return;
                    }
                    let result = match current.current_step() {
                        Some(step)
                            if step.exercise_id == "image-vocabulary"
                                && matches!(&step.readiness, ExerciseReadiness::Ready) =>
                        {
                            persistence::regenerate_image(&store, current, &step_id)
                        }
                        _ => persistence::retry_generation(&store, current, &step_id),
                    };
                    session.dispatch(SessionAction::Replace(Some(result)));
                })
            };
            let exercise_content = exercise::render_exercise(
                saved,
                step,
                &query,
                on_advance,
                on_retry,
                on_hanzi_ready_change,
            );
            let surface_state = match &step.readiness {
                ExerciseReadiness::NeedsGeneration
                | ExerciseReadiness::Queued
                | ExerciseReadiness::Generating => ExerciseSurfaceState::Preparing,
                ExerciseReadiness::Failed(_) => ExerciseSurfaceState::Failed,
                _ => ExerciseSurfaceState::Ready,
            };
            html! {
                <ExerciseSurface key={step.id.clone()} state={surface_state}>
                    {exercise_content}
                </ExerciseSurface>
            }
        }
    };

    let progress = match &session.snapshot {
        Some(Ok(saved)) => {
            let active_hanzi_id = saved.current_step().and_then(|step| {
                matches!(
                    step.exercise_id.as_str(),
                    "write-hanzi" | "character-builder"
                )
                .then_some(step.id.as_str())
            });
            let completed = preview_progress(
                saved.current,
                active_hanzi_id,
                (*hanzi_ready_preview).as_ref(),
            );
            Some((
                completed,
                saved.steps.len(),
                saved.session_mode.is_endless(),
            ))
        }
        _ => None,
    };
    let layout_classes = "flex w-full flex-1 flex-col items-center justify-center gap-3 sm:gap-4";
    let content_classes = "w-full min-w-0";
    let transition_step = match &session.snapshot {
        Some(Ok(saved)) if !saved.is_completed() => saved
            .current_step()
            .map(|step| step.id.clone())
            .unwrap_or_else(|| "completed".to_owned()),
        Some(Ok(_)) => "completed".to_owned(),
        Some(Err(_)) => "unavailable".to_owned(),
        None => "restoring".to_owned(),
    };
    let lifecycle_state = match &session.snapshot {
        None => "restoring",
        Some(Err(_)) => "unavailable",
        Some(Ok(saved)) if saved.is_completed() => "completed",
        Some(Ok(saved)) if saved.current_step().is_some_and(|step| {
            matches!(&step.readiness, ExerciseReadiness::Queued | ExerciseReadiness::Generating)
        }) => "preparing",
        Some(Ok(_)) => "active",
    };
    html! {
        <main
            data-component="local-practice-session-page"
            data-state={lifecycle_state}
            class="mx-auto flex min-h-dvh w-full max-w-4xl flex-col px-3 py-4 sm:px-5 sm:py-6"
        >
            <div class="relative mb-3 flex min-h-11 w-full items-center justify-center" data-practice-session-toolbar="">
                <span class="absolute left-0 top-1/2 z-10 -translate-y-1/2" title="Leave session" data-practice-leave="">
                {if !matches!(&session.snapshot, Some(Ok(saved)) if saved.is_completed()) { html! {
                    <Link<Route> to={Route::PracticeSetup}
                        classes="inline-flex size-11 items-center justify-center rounded-full border border-line bg-surface/95 text-ink shadow-lg backdrop-blur-md transition-[background-color,border-color,transform] duration-200 hover:-translate-x-0.5 hover:border-brand-action hover:bg-accent-soft focus-visible:outline focus-visible:outline-2 focus-visible:outline-accent motion-reduce:transition-none">
                        <Icon data={IconData::LUCIDE_ARROW_LEFT} width="22" height="22" />
                        <span class="sr-only">{"Leave session"}</span>
                    </Link<Route>>
                } } else { Html::default() }}
                </span>
                {if let Some((completed, total, endless)) = progress {
                    html! { <CreatureProgress {completed} {total} {endless} /> }
                } else { Html::default() }}
            </div>
            <div class={layout_classes} data-practice-progress-layout="top">
                <div class={content_classes}>
                    <div class="practice-round mx-auto w-full max-w-4xl" data-practice-exercise-workspace="">
                        <ExerciseTransition step_id={transition_step}>
                            {if let Some(Ok(saved)) = &session.snapshot {
                                if saved.is_completed() {
                                    content.clone()
                                } else {
                                    html! {
                                        <ExerciseFrame
                                            position={saved.current + 1}
                                            total={saved.steps.len()}
                                            endless={saved.session_mode.is_endless()}
                                            on_finish_endless={if saved.session_mode.is_endless() && saved.current > 0 { Some(on_finish_endless.clone()) } else { None }}
                                        >
                                            {content.clone()}
                                        </ExerciseFrame>
                                    }
                                }
                            } else {
                                content.clone()
                            }}
                        </ExerciseTransition>
                    </div>
                </div>
            </div>
        </main>
    }
}
