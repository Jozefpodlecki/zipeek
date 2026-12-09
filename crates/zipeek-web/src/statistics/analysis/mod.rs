use zipeek_core::WordId;
use zipeek_browser::storage::BrowserLockError;
mod coordinator;
mod evidence;
mod material_progress;

pub use material_progress::use_material_progress;
use material_progress::MaterialProgressProvider;

pub use evidence::current_analysis;

use std::rc::Rc;
use thiserror::Error;
use yew::prelude::*;
use zipeek_browser::pedagogy_worker::WorkerClientError;
use zipeek_pedagogy::learning::{LearningItem, analysis::ItemAnalysis};

use crate::platform::{
    browser::{use_browser_document, use_browser_window},
    service_hooks::use_database_service,
};
use crate::settings::use_preferences_service;
use crate::shared::notifications::use_notification_bus;
use crate::simulator::{SimulatorTaskContext, TaskPhase};
use zipeek_services::learning::{LearningHistoryError, LearningHistoryRepository};
use coordinator::{AnalysisCoordinator, AnalysisMode};

#[derive(Debug, Error)]
pub enum AnalysisError {
    #[error(transparent)]
    History(#[from] LearningHistoryError),
    #[error(transparent)]
    Worker(#[from] WorkerClientError),
    #[error(transparent)]
    Lock(#[from] BrowserLockError),
    #[error("Learning preferences unavailable: {0}")]
    Preference(String),
    #[error("Invalid committed recognition evidence: {0}")]
    InvalidEvidence(String),
    #[error("Committed recognition evidence changed during analysis; refresh to retry")]
    EvidenceChanged,
    #[error("Recognition analysis failed: {0}")]
    Execution(String),
    #[error("Recognition analysis cancelled")]
    Cancelled,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AnalysisResult {
    pub items: Vec<ItemAnalysis>,
}

impl AnalysisResult {
    pub fn accepted_attempts(&self) -> usize {
        self.items.iter().map(|item| item.accepted_attempts).sum()
    }

    pub fn supporting_attempts(&self) -> usize {
        self.items.iter().map(|item| item.supporting_attempts).sum()
    }

    pub fn review_word_ids(&self) -> impl Iterator<Item = WordId> + '_ {
        self.review_items().filter_map(|item| match item {
            LearningItem::Vocabulary(id) => WordId::try_from(i64::from(*id)).ok(),
            _ => None,
        })
    }

    pub fn review_items(&self) -> impl Iterator<Item = &LearningItem> {
        self.items
            .iter()
            .filter(|item| item.needs_review)
            .map(|item| &item.item)
    }
}

#[derive(Clone)]
pub enum AnalysisState {
    Disabled,
    Checking,
    DisabledChecked,
    Paused,
    Running,
    Ready(Rc<AnalysisResult>),
    Failed(Rc<AnalysisError>),
}

impl PartialEq for AnalysisState {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Disabled, Self::Disabled)
            | (Self::Paused, Self::Paused)
            | (Self::Running, Self::Running)
            | (Self::Checking, Self::Checking) => true,
            (Self::DisabledChecked, Self::DisabledChecked) => true,
            (Self::Ready(a), Self::Ready(b)) => Rc::ptr_eq(a, b),
            (Self::Failed(a), Self::Failed(b)) => Rc::ptr_eq(a, b),
            _ => false,
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct PedagogyAnalysisContext {
    pub state: AnalysisState,
    pub refresh: Callback<()>,
}

#[derive(Properties, PartialEq)]
pub struct PedagogyAnalysisProviderProps {
    pub children: Children,
}

fn mode(recording: Result<bool, String>, paused: bool) -> AnalysisMode {
    match recording {
        Err(error) => AnalysisMode::PreferenceFailed(error),
        Ok(false) => AnalysisMode::Disabled,
        Ok(true) if paused => AnalysisMode::Paused,
        Ok(true) => AnalysisMode::Enabled,
    }
}

#[function_component(PedagogyAnalysisProvider)]
pub fn pedagogy_analysis_provider(props: &PedagogyAnalysisProviderProps) -> Html {
    let preferences = use_preferences_service();
    let notifications = use_notification_bus();
    let database = use_database_service();
    let window = use_browser_window();
    let document = use_browser_document();
    let simulator = use_context::<SimulatorTaskContext>();
    let paused = simulator.as_ref().is_some_and(|context| {
        matches!(
            context.state.phase,
            TaskPhase::Running | TaskPhase::Stopping
        )
    });
    let state = use_state_eq(|| AnalysisState::Disabled);
    let coordinator = {
        let state = state.clone();
        use_state(move || {
            Rc::new(AnalysisCoordinator::new(
                LearningHistoryRepository::new(database.clone()),
                window,
                document,
                Callback::from(move |value| state.set(value)),
            ))
        })
    };
    {
        let coordinator = (*coordinator).clone();
        let recording = notifications.recording.clone();
        let learning = notifications.learning.clone();
        let preferences = preferences.clone();
        use_effect_with(paused, move |paused| {
            let paused = *paused;
            coordinator.configure(mode(preferences.recording_enabled(), paused));
            let recording_subscription = {
                let coordinator = coordinator.clone();
                let preferences = preferences.clone();
                recording.subscribe(move || {
                    coordinator.configure(mode(preferences.recording_enabled(), paused))
                })
            };
            let learning_subscription = {
                let coordinator = coordinator.clone();
                let preferences = preferences.clone();
                learning.subscribe(move || {
                    coordinator.configure(mode(preferences.recording_enabled(), paused));
                    coordinator.request();
                })
            };
            move || drop((recording_subscription, learning_subscription))
        });
    }
    {
        let coordinator = (*coordinator).clone();
        use_effect_with((), move |_| {
            move || coordinator.configure(AnalysisMode::Closed)
        });
    }
    let refresh = {
        let coordinator = (*coordinator).clone();
        let preferences = preferences.clone();
        Callback::from(move |()| {
            coordinator.configure(mode(preferences.recording_enabled(), paused));
            coordinator.refresh();
        })
    };
    let context = PedagogyAnalysisContext {
        state: (*state).clone(),
        refresh,
    };
    html! {
        <ContextProvider<PedagogyAnalysisContext> context={context}>
            <MaterialProgressProvider>{for props.children.iter()}</MaterialProgressProvider>
        </ContextProvider<PedagogyAnalysisContext>>
    }
}

#[hook]
pub fn use_pedagogy_analysis() -> PedagogyAnalysisContext {
    use_context::<PedagogyAnalysisContext>()
        .expect("PedagogyAnalysisProvider must wrap the application")
}
