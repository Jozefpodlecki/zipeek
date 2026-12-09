use crate::platform::ai::use_ai_runtime;
use crate::platform::service_hooks::use_native_image;
use crate::settings::use_preferences_service;
use futures::future::{AbortHandle, Abortable};
use std::{cell::RefCell, collections::HashMap, rc::Rc};

use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;

use crate::courses::use_material_repository;
use crate::practice::generated as practice_generated;
use crate::practice::session_hooks::use_practice_session_store;
use crate::practice::session_store::ExerciseConfiguration;
use crate::practice::session_store::{ExerciseReadiness, PracticeSessionError};
use crate::practice::use_practice_repository;

use super::{
    generation,
    state::{SessionAction, SessionState},
};

#[hook]
pub fn use_exercise_generation(
    session: UseReducerHandle<SessionState>,
    session_id: String,
) -> Rc<RefCell<u64>> {
    let cap_ai = use_ai_runtime();
    let cap_native_image = use_native_image();
    let cap_preferences = use_preferences_service();
    let word_queries = use_practice_repository();
    let courses = use_material_repository();
    let preferences = cap_preferences.clone();
    let store = use_practice_session_store();
    let image = cap_native_image.clone();
    let ai_service = cap_ai.clone();
    let mounted = use_mut_ref(|| true);
    let active_session_id = use_mut_ref(|| session_id.clone());
    let generation_epoch = use_mut_ref(|| 0_u64);
    let active_task = use_mut_ref(|| None::<AbortHandle>);
    *active_session_id.borrow_mut() = session_id.clone();
    {
        let mounted = mounted.clone();
        let active_task = active_task.clone();
        use_effect_with(session_id, move |_| {
            *mounted.borrow_mut() = true;
            move || {
                *mounted.borrow_mut() = false;
                if let Some(task) = active_task.borrow_mut().take() {
                    task.abort();
                }
            }
        });
    }
    {
        let state = session.clone();
        let store = store.clone();
        let word_queries = word_queries.clone();
        let courses = courses.clone();
        let image = image.clone();
        let ai_service = ai_service.clone();
        let preferences = preferences.clone();
        let mounted = mounted.clone();
        let active_session_id = active_session_id.clone();
        let generation_epoch = generation_epoch.clone();
        let active_task = active_task.clone();
        use_effect_with(session.snapshot.clone(), move |snapshot| {
            if !matches!(snapshot, Some(Ok(saved)) if saved.completed_at.is_none())
                && let Some(task) = active_task.borrow_mut().take()
            {
                task.abort();
            }
            if let Some(Ok(saved)) = snapshot {
                let already_generating = saved
                    .steps
                    .iter()
                    .any(|step| matches!(&step.readiness, ExerciseReadiness::Generating));
                if !already_generating
                    && active_task.borrow().is_none()
                    && saved.completed_at.is_none()
                    && let Some(next) = saved.pending_generation().next()
                {
                    let mut started = saved.clone();
                    let step_id = next.id.clone();
                    let exercise_id = next.exercise_id.clone();
                    let seed = next.instance_seed;
                    if let Ok(attempt) = started.start_generation(&step_id) {
                        let start_identity = state.operation(saved);
                        let completion_identity = state.operation(&started);
                        let state = state.clone();
                        let store = store.clone();
                        let word_queries = word_queries.clone();
                        let courses = courses.clone();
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
                        let (abort, registration) = AbortHandle::new_pair();
                        if let Some(previous) = active_task.borrow_mut().replace(abort) {
                            previous.abort();
                        }
                        let task_slot = active_task.clone();
                        let task_epoch = generation_epoch.clone();
                        let task_mounted = mounted.clone();
                        let task_state = state.clone();
                        let task_identity = start_identity.clone();
                        let lease_store = store.clone();
                        let recovery_store = store.clone();
                        let recovery_id = started.id.clone();
                        let operation = async move {
                            let saved_result = store.save(&started).await;
                            if !*mounted.borrow() || *generation_epoch.borrow() != revision {
                                return None;
                            }
                            match saved_result {
                                Ok(()) => state.dispatch(SessionAction::Applied {
                                    identity: start_identity,
                                    result: Ok(started.clone()),
                                }),
                                Err(error) => {
                                    let result = if error == PracticeSessionError::OutOfDate {
                                        store.load(&started.id)
                                    } else {
                                        Err(error)
                                    };
                                    return Some(SessionAction::Applied {
                                        identity: start_identity,
                                        result,
                                    });
                                }
                            }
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
                                    ExerciseConfiguration::Matching(options) => {
                                        Some(options.pair_count)
                                    }
                                    _ => None,
                                });
                            let narrative = started
                                .exercise_configurations
                                .get(&exercise_id)
                                .and_then(|config| match config {
                                    ExerciseConfiguration::StoryBuilder(settings) => {
                                        Some(settings.0)
                                    }
                                    ExerciseConfiguration::ReadingComprehension(settings) => {
                                        Some(settings.0)
                                    }
                                    ExerciseConfiguration::ConversationPractice(settings)
                                    | ExerciseConfiguration::DialogueResponse(settings) => {
                                        Some(settings.0)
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
                                    saved_sentences: started
                                        .sentences
                                        .as_ref()
                                        .map(|snapshot| snapshot.records()),
                                    seed,
                                    translation_direction: started.translation_direction(),
                                    translation_ordinal,
                                    transformation_pattern: match started
                                        .steps
                                        .iter()
                                        .find(|step| step.id == step_id)
                                        .and_then(|step| {
                                            started
                                                .exercise_configurations
                                                .get(&step.configuration_id)
                                        }) {
                                        Some(ExerciseConfiguration::SentenceTransformation(
                                            options,
                                        )) => options.patterns,
                                        _ => Default::default(),
                                    },
                                    matching_pairs,
                                    narrative,
                                    narrative_patterns: match started
                                        .exercise_configurations
                                        .get(&exercise_id)
                                    {
                                        Some(ExerciseConfiguration::StoryBuilder(settings)) => {
                                            settings.1
                                        }
                                        Some(ExerciseConfiguration::ReadingComprehension(
                                            settings,
                                        )) => settings.1,
                                        Some(
                                            ExerciseConfiguration::ConversationPractice(settings)
                                            | ExerciseConfiguration::DialogueResponse(settings),
                                        ) => settings.1,
                                        _ => Default::default(),
                                    },
                                    image_options,
                                    phrase_options: match started
                                        .exercise_configurations
                                        .get(&exercise_id)
                                    {
                                        Some(ExerciseConfiguration::PhraseBuilder(options)) => {
                                            *options
                                        }
                                        _ => Default::default(),
                                    },
                                },
                                practice_generated::GenerationServices {
                                    practice: &word_queries,
                                    courses: &courses,
                                    preferences: &preferences,
                                    image: &image,
                                    ai_client: &ai_service,
                                },
                            )
                            .await;
                            if !*mounted.borrow()
                                || *generation_epoch.borrow() != revision
                                || active_session_id.borrow().as_str() != started.id.as_str()
                            {
                                return None;
                            }
                            let store = store.clone();
                            let result = generation::reconcile_generation(
                                &store,
                                &started.id,
                                &step_id,
                                attempt,
                                result,
                            )
                            .await;
                            result.map(|result| SessionAction::Applied {
                                identity: completion_identity,
                                result,
                            })
                        };
                        spawn_local(async move {
                            let result = lease_store.with_generation(move || async move {
                                match Abortable::new(operation, registration).await {
                                    Ok(Some(action)) => Ok(Some(action)),
                                    Ok(None) | Err(_) => {
                                        let recovered = recovery_store.update(&recovery_id, |current| {
                                            Ok(current.recover_interrupted_generation())
                                        }).await;
                                        if let Err(error) = recovered
                                            && error != PracticeSessionError::NotFound
                                        {
                                            log::error!("Could not recover interrupted Practice generation: {error}");
                                        }
                                        Ok(None)
                                    }
                                }
                            }).await;
                            if *task_epoch.borrow() != revision {
                                return;
                            }
                            task_slot.borrow_mut().take();
                            if !*task_mounted.borrow() {
                                return;
                            }
                            match result {
                                Ok(Some(action)) => task_state.dispatch(action),
                                Ok(None) => {}
                                Err(error) => task_state.dispatch(SessionAction::Applied {
                                    identity: task_identity,
                                    result: Err(error),
                                }),
                            }
                        });
                    }
                }
            }
        });
    }

    generation_epoch
}
