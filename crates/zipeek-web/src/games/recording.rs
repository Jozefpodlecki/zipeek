use crate::platform::service_hooks::use_database_service;
use crate::platform::storage::use_local_storage;
use crate::practice::RecordingPreference;
use crate::practice::recording_preference;
use crate::shared::notifications::use_notification_bus;
use crate::shared::randomness;
use crate::statistics::LearningClock;
use crate::statistics::LearningHistoryRepository;
use chrono::Utc;
use std::{cell::Cell, rc::Rc};
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use zipeek_pedagogy::learning::games::{GameResult, GameSummary};
use zipeek_pedagogy::learning::recorded_games::{RecordedGameDetails, RecordedGameResult};
use zipeek_pedagogy::learning::{
    EVIDENCE_VERSION, EventId, LearningEvent, LearningEventKind, RecordingSource,
};

#[derive(Default)]
struct RecordingSession {
    started: Option<(String, Option<i64>)>,
    event: Option<LearningEvent>,
}

#[hook]
pub fn use_game_recording(active: bool, details: Option<RecordedGameDetails>) -> Html {
    let cap_local_storage = use_local_storage();
    let cap_database_service = use_database_service();
    let cap_notifications = use_notification_bus();
    let session = use_mut_ref(RecordingSession::default);
    let status = use_state(|| None::<Result<(), String>>);
    let retry = use_state(|| 0u32);
    {
        let session = session.clone();
        let status = status.clone();
        let database = cap_database_service.clone();
        let storage = cap_local_storage.clone();
        let notifications = cap_notifications.learning.clone();
        use_effect_with((active, details, *retry), move |(active, details, _)| {
            let alive = Rc::new(Cell::new(true));
            if !*active {
                *session.borrow_mut() = RecordingSession::default();
                status.set(None);
            } else {
                if details.is_none() && session.borrow().event.is_some() {
                    *session.borrow_mut() = RecordingSession::default();
                    status.set(None);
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
                        Err(error) => status.set(Some(Err(error))),
                    }
                }
                if let Some(details) = details {
                    let result = (|| {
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
                            id: EventId(id),
                            started_at_ms: start,
                            completed_at: LearningClock::capture(now)
                                .map_err(|error| error.to_string())?,
                            source: RecordingSource::Learner,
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
                            status.set(None);
                            let alive = alive.clone();
                            spawn_local(async move {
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
                                if alive.get() {
                                    status.set(Some(result));
                                }
                            });
                        }
                        Ok(None) => status.set(Some(Err(
                            "Game history recording is disabled in Settings".into(),
                        ))),
                        Err(error) => status.set(Some(Err(error))),
                    }
                }
            }
            move || alive.set(false)
        });
    }
    let retry_recording = {
        let retry = retry.clone();
        Callback::from(move |_: MouseEvent| retry.set(retry.wrapping_add(1)))
    };
    match &*status {
        Some(Err(error)) => {
            html! {<div class="rounded-lg border border-line bg-surface p-3 text-sm text-muted" role="status" data-game-recording="failed"><p>{error}</p><button type="button" class="mt-2 rounded border border-line px-3 py-2" onclick={retry_recording}>{"Retry recording"}</button></div>}
        }
        Some(Ok(())) => {
            html! {<span class="sr-only" role="status" data-game-recording="saved">{"Game result saved"}</span>}
        }
        None => Html::default(),
    }
}
