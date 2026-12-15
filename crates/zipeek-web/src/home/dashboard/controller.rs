use crate::platform::service_hooks::use_database_service;
use crate::settings::use_preferences_service;
use crate::shared::notifications::Revision;
use zipeek_plugin_web::contexts::notifications::use_notification_bus;
use crate::simulator::{SimulatorTaskContext, TaskPhase};
use crate::statistics::{LearningSummaryError, home_summary};
use std::{cell::Cell, rc::Rc};
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use zipeek_application::statistics::LearningSummary;
use zipeek_services::learning::LearningHistoryRepository;

#[derive(Clone)]
pub enum HomeLearningState {
    Disabled,
    Loading,
    Simulating,
    Empty,
    Available(Rc<LearningSummary>),
    PreferenceFailed(String),
    Failed(Rc<LearningSummaryError>),
}

type SummaryResult = Result<Rc<LearningSummary>, Rc<LearningSummaryError>>;

#[hook]
pub fn use_home_learning() -> (HomeLearningState, Callback<MouseEvent>) {
    let preferences = use_preferences_service();
    let notifications = use_notification_bus();
    let database = use_database_service();
    let revision = use_reducer_eq(Revision::default);
    let simulator = use_context::<SimulatorTaskContext>();
    let phase = simulator.as_ref().map(|context| context.state.phase);
    let paused = matches!(phase, Some(TaskPhase::Running | TaskPhase::Stopping));
    let enabled = preferences.recording_enabled();
    let loaded = use_state(|| None::<(u64, Option<TaskPhase>, SummaryResult)>);
    {
        let recording = notifications.recording.clone();
        let learning = notifications.learning.clone();
        let revision = revision.dispatcher();
        use_effect_with((), move |_| {
            let changed = revision.clone();
            let recording = recording.subscribe(move || changed.dispatch(()));
            let learning = learning.subscribe(move || revision.dispatch(()));
            move || drop((recording, learning))
        });
    }
    {
        let loaded = loaded.clone();
        let repository = LearningHistoryRepository::new(database);
        use_effect_with(
            (enabled.clone(), revision.0, phase),
            move |(enabled, revision, phase)| {
                let active = Rc::new(Cell::new(true));
                loaded.set(None);
                if matches!(enabled, Ok(true))
                    && !matches!(phase, Some(TaskPhase::Running | TaskPhase::Stopping))
                {
                    let revision = *revision;
                    let phase = *phase;
                    let pending = active.clone();
                    spawn_local(async move {
                        let result = home_summary(&repository)
                            .await
                            .map(Rc::new)
                            .map_err(Rc::new);
                        if pending.get() {
                            loaded.set(Some((revision, phase, result)));
                        }
                    });
                }
                move || active.set(false)
            },
        );
    }
    let state = match enabled {
        Err(error) => HomeLearningState::PreferenceFailed(error),
        Ok(false) => HomeLearningState::Disabled,
        Ok(true) if paused => HomeLearningState::Simulating,
        Ok(true) => match loaded.as_ref() {
            Some((loaded_revision, loaded_phase, result))
                if *loaded_revision == revision.0 && *loaded_phase == phase =>
            {
                match result {
                    Ok(summary) if summary.is_empty() => HomeLearningState::Empty,
                    Ok(summary) => HomeLearningState::Available(summary.clone()),
                    Err(error) => HomeLearningState::Failed(error.clone()),
                }
            }
            _ => HomeLearningState::Loading,
        },
    };
    let retry = Callback::from(move |_: MouseEvent| revision.dispatch(()));
    (state, retry)
}
