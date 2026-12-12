use crate::courses::use_material_repository;
use crate::platform::service_hooks::use_database_service;
use crate::shared::notifications::use_notification_bus;
use std::{cell::Cell, rc::Rc};
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use zipeek_core::material::Revision;
use zipeek_db::learning::material_progress::MaterialProgress;
use zipeek_services::dictionary::DbError;

#[derive(Clone)]
struct ProgressFailure(Rc<DbError>);

impl PartialEq for ProgressFailure {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

type ProgressRows = Rc<[MaterialProgress]>;

#[derive(Clone, PartialEq)]
enum ProgressState {
    Idle,
    Loading {
        revision: Revision,
        previous: Option<ProgressRows>,
        rerun: bool,
    },
    Ready(ProgressRows),
    Failed {
        previous: Option<ProgressRows>,
        error: ProgressFailure,
    },
}

impl ProgressState {
    fn rows(&self) -> Option<&ProgressRows> {
        match self {
            Self::Ready(rows) => Some(rows),
            Self::Loading { previous, .. } | Self::Failed { previous, .. } => previous.as_ref(),
            Self::Idle => None,
        }
    }

    fn request(&self) -> Option<Revision> {
        match self {
            Self::Loading { revision, .. } => Some(*revision),
            _ => None,
        }
    }
}

#[derive(Clone, PartialEq)]
struct ProgressLifecycle {
    revision: Revision,
    state: ProgressState,
}

impl Default for ProgressLifecycle {
    fn default() -> Self {
        Self {
            revision: Revision::INITIAL,
            state: ProgressState::Idle,
        }
    }
}

enum ProgressAction {
    Initialize,
    Refresh,
    Completed(Revision, Result<Vec<MaterialProgress>, DbError>),
}

impl ProgressLifecycle {
    fn begin(&mut self, previous: Option<ProgressRows>) {
        if let Some(revision) = self.revision.next() {
            self.revision = revision;
            self.state = ProgressState::Loading {
                revision,
                previous,
                rerun: false,
            };
        } else {
            self.state = ProgressState::Failed {
                previous,
                error: ProgressFailure(Rc::new(DbError::Operation {
                    operation: "Refreshing material progress",
                    message: "Projection revision exhausted".into(),
                })),
            };
        }
    }
}

impl Reducible for ProgressLifecycle {
    type Action = ProgressAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let mut next = (*self).clone();
        match action {
            ProgressAction::Initialize => next.begin(None),
            ProgressAction::Refresh => {
                if let ProgressState::Loading { rerun, .. } = &mut next.state {
                    if *rerun {
                        return self;
                    }
                    *rerun = true;
                } else {
                    next.begin(self.state.rows().cloned());
                }
            }
            ProgressAction::Completed(revision, result) => {
                let ProgressState::Loading {
                    revision: current,
                    previous,
                    rerun,
                } = &self.state
                else {
                    return self;
                };
                if revision != *current {
                    return self;
                }
                next.state = match result {
                    Ok(rows) => ProgressState::Ready(rows.into()),
                    Err(error) => ProgressState::Failed {
                        previous: previous.clone(),
                        error: ProgressFailure(Rc::new(error)),
                    },
                };
                if *rerun {
                    let previous = next.state.rows().cloned();
                    next.begin(previous);
                }
            }
        }
        Rc::new(next)
    }
}

#[derive(Clone, PartialEq)]
pub struct MaterialProgressContext(UseReducerHandle<ProgressLifecycle>);

impl MaterialProgressContext {
    pub fn rows(&self) -> Option<&[MaterialProgress]> {
        self.0.state.rows().map(|rows| rows.as_ref())
    }

    pub fn error(&self) -> Option<&DbError> {
        match &self.0.state {
            ProgressState::Failed { error, .. } => Some(error.0.as_ref()),
            _ => None,
        }
    }

    pub fn label(&self) -> &'static str {
        match &self.0.state {
            ProgressState::Idle | ProgressState::Loading { .. } => "loading",
            ProgressState::Ready(_) => "ready",
            ProgressState::Failed { .. } => "failed",
        }
    }

    pub fn refresh(&self) {
        self.0.dispatch(ProgressAction::Refresh);
    }
}

#[derive(Properties, PartialEq)]
pub struct MaterialProgressProviderProps {
    pub children: Children,
}

#[function_component(MaterialProgressProvider)]
pub fn material_progress_provider(props: &MaterialProgressProviderProps) -> Html {
    let repository = use_material_repository();
    let personal = use_database_service();
    let notifications = use_notification_bus();
    let lifecycle = use_reducer_eq(ProgressLifecycle::default);
    {
        let lifecycle = lifecycle.clone();
        use_effect_with(
            (
                repository.clone(),
                personal.clone(),
                notifications.learning.clone(),
            ),
            move |(_, _, learning)| {
                lifecycle.dispatch(ProgressAction::Initialize);
                let subscription =
                    learning.subscribe(move || lifecycle.dispatch(ProgressAction::Refresh));
                move || drop(subscription)
            },
        );
    }
    {
        let request = lifecycle.state.request();
        let lifecycle = lifecycle.clone();
        use_effect_with(
            (repository, personal, request),
            move |(repository, personal, request)| {
                let active = Rc::new(Cell::new(true));
                if let Some(revision) = *request {
                    let task_active = active.clone();
                    let repository = repository.clone();
                    let personal = personal.clone();
                    spawn_local(async move {
                        let result = repository.refresh_progress(&personal).await;
                        if let Err(error) = &result {
                            log::warn!("Material progress refresh failed: {error}");
                        }
                        if task_active.get() {
                            lifecycle.dispatch(ProgressAction::Completed(revision, result));
                        }
                    });
                }
                move || active.set(false)
            },
        );
    }
    html! {
        <ContextProvider<MaterialProgressContext> context={MaterialProgressContext(lifecycle)}>
            {for props.children.iter()}
        </ContextProvider<MaterialProgressContext>>
    }
}

#[hook]
pub fn use_material_progress() -> MaterialProgressContext {
    use_context::<MaterialProgressContext>()
        .expect("MaterialProgressProvider must wrap the application")
}
