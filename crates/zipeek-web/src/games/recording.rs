use crate::platform::service_hooks::use_database_service;
use crate::platform::storage::{use_local_storage, use_storage_generation};
use crate::practice::recording_preference;
use zipeek_plugin_web::contexts::notifications::{use_notification_bus, use_notification_service};
use crate::shared::randomness;
use chrono::Utc;
use std::{cell::Cell, rc::Rc};
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use zipeek_application::practice::session::RecordingPreference;
use zipeek_browser::time::LearningClock;
use zipeek_pedagogy::learning::games::{GameResult, GameSummary};
use zipeek_pedagogy::learning::recorded_games::{RecordedGameDetails, RecordedGameResult};
use zipeek_pedagogy::learning::{
    EVIDENCE_VERSION, EventId, LearningEvent, LearningEventKind, RecordingSource,
};
use zipeek_services::learning::LearningHistoryRepository;

#[derive(Default)]
struct RecordingSession {
    started: Option<(String, Option<i64>)>,
    event: Option<LearningEvent>,
}

#[hook]
pub fn use_game_recording(active: bool, details: Option<RecordedGameDetails>) -> Html {
    let cap_local_storage = use_local_storage();
    let generation = use_storage_generation();
    let cap_database_service = use_database_service();
    let cap_notifications = use_notification_bus();
    let session = use_mut_ref(RecordingSession::default);
    let saved = use_state_eq(|| false);
    let notification_service = use_notification_service();
    {
        let session = session.clone();
        let saved = saved.clone();
        let database = cap_database_service.clone();
        let storage = cap_local_storage.clone();
        let notifications = cap_notifications.learning.clone();
        use_effect_with((active, details), move |(active, details)| {
            let alive = Rc::new(Cell::new(true));
            if !*active {
                *session.borrow_mut() = RecordingSession::default();
                saved.set(false);
            } else {
                if details.is_none() && session.borrow().event.is_some() {
                    *session.borrow_mut() = RecordingSession::default();
                    saved.set(false);
                }
                if session.borrow().started.is_none() {
                    let now = Utc::now().timestamp_millis();
                    match randomness::random_seed() {
                        Ok(seed) => {
                            session.borrow_mut().started = Some((
                                format!("game-{now}-{seed:016x}"),
                                details.is_none().then_some(now),
                            ))
                        }
                        Err(error) => log::warn!("Game recording identity unavailable: {error}"),
                    }
                }
                if let Some(details) = details {
                    let result: Result<Option<LearningEvent>, String> = (|| {
                        if let Some(generation) = &generation {
                            generation
                                .ensure_current()
                                .map_err(|error| error.to_string())?;
                        }
                        if recording_preference(&storage)? == RecordingPreference::Disabled {
                            return Ok(None);
                        }
                        if let Some(event) = session.borrow().event.clone() {
                            return Ok(Some(event));
                        }
                        let (id, start) = session
                            .borrow()
                            .started
                            .clone()
                            .ok_or("Game recording did not start")?;
                        let now = Utc::now().timestamp_millis();
                        let elapsed = start
                            .map(|start| {
                                u32::try_from(((now - start).max(1) + 999) / 1000)
                                    .map_err(|_| "Game duration exceeds recording limit")
                            })
                            .transpose()?;
                        let event = LearningEvent {
                            version: EVIDENCE_VERSION,
                            practice_session_id: None,
                            id: EventId(id),
                            started_at_ms: start,
                            completed_at: LearningClock::capture(now)
                                .map_err(|error| error.to_string())?,
                            source: RecordingSource::Learner,
                            recognition_policy: Default::default(),
                            context: None,
                            activity: LearningEventKind::Game(GameResult::Recorded(
                                RecordedGameResult {
                                    summary: GameSummary {
                                        elapsed_seconds: elapsed,
                                        completed: true,
                                    },
                                    details: details.clone(),
                                },
                            )),
                        };
                        event.validate().map_err(|error| error.to_string())?;
                        session.borrow_mut().event = Some(event.clone());
                        Ok(Some(event))
                    })();
                    match result {
                        Ok(Some(event)) => {
                            saved.set(false);
                            let alive = alive.clone();
                            let notification_service = notification_service.clone();
                            let generation = generation.clone();
                            spawn_local(async move {
                                if let Some(generation) = &generation {
                                    if generation.ensure_current().is_err() {
                                        return;
                                    }
                                }
                                let result = match event.encode() {
                                    Ok(json) => LearningHistoryRepository::new(database.clone())
                                        .commit(&event.id.0, &json)
                                        .await
                                        .map_err(|error| error.to_string()),
                                    Err(error) => Err(error.to_string()),
                                };
                                if result.is_ok() {
                                    notifications.publish();
                                }
                                if let Err(error) = &result {
                                    notification_service
                                        .error(format!("Could not save game history: {error}"));
                                }
                                if alive.get() {
                                    saved.set(result.is_ok());
                                }
                            });
                        }
                        Ok(None) => saved.set(false),
                        Err(error) => {
                            notification_service
                                .error(format!("Could not save game history: {error}"));
                            saved.set(false);
                        }
                    }
                }
            }
            move || alive.set(false)
        });
    }
    if *saved {
        html! {
            <span
                class="sr-only"
                role="status"
                data-game-recording="saved"
            >
                {"Game result saved"}
            </span>
        }
    } else {
        Html::default()
    }
}
