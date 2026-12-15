use std::{cell::Cell, rc::Rc};

use futures::future::{Either, select};
use gloo::timers::future::TimeoutFuture;
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use zipeek_db::refinement::{WorkerConfig, WorkerPhase, WorkerStatus};
use zipeek_services::refinement::RefinementService;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PendingCommand {
    Start,
    Stop,
}

pub enum WorkerCommand {
    Start(WorkerConfig),
    Stop,
}

impl WorkerCommand {
    fn kind(&self) -> PendingCommand {
        match self {
            Self::Start(_) => PendingCommand::Start,
            Self::Stop => PendingCommand::Stop,
        }
    }
}

#[derive(Clone, Default, PartialEq, Eq)]
pub struct WorkerView {
    pub status: Option<WorkerStatus>,
    pub pending: Option<PendingCommand>,
    pub poll_error: Option<String>,
    pub command_error: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum WorkerDisplayPhase {
    Connecting,
    RequestingStart,
    RequestingStop,
    Unavailable,
    Known(WorkerPhase),
}

impl WorkerDisplayPhase {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Connecting => "Connecting",
            Self::RequestingStart => "Requesting start",
            Self::RequestingStop => "Requesting stop",
            Self::Unavailable => "Status unavailable",
            Self::Known(WorkerPhase::Stopped) => "Stopped",
            Self::Known(WorkerPhase::Starting) => "Starting",
            Self::Known(WorkerPhase::Running) => "Running",
            Self::Known(WorkerPhase::Stopping) => "Stopping",
            Self::Known(WorkerPhase::Failed) => "Failed",
        }
    }
}

impl WorkerView {
    fn phase(&self) -> Option<WorkerPhase> {
        self.status.as_ref().map(|status| status.phase)
    }

    pub fn active(&self) -> bool {
        matches!(
            self.phase(),
            Some(WorkerPhase::Starting | WorkerPhase::Running | WorkerPhase::Stopping)
        )
    }

    pub fn can_stop(&self) -> bool {
        self.pending.is_none()
            && (self.poll_error.is_some()
                || matches!(
                    self.phase(),
                    Some(WorkerPhase::Starting | WorkerPhase::Running)
                ))
    }

    pub fn displayed_status(&self) -> Option<&WorkerStatus> {
        self.status
            .as_ref()
            .filter(|_| self.pending != Some(PendingCommand::Start))
    }

    pub fn display_phase(&self) -> WorkerDisplayPhase {
        match self.pending {
            Some(PendingCommand::Start) => WorkerDisplayPhase::RequestingStart,
            Some(PendingCommand::Stop) => WorkerDisplayPhase::RequestingStop,
            None if self.poll_error.is_some() => WorkerDisplayPhase::Unavailable,
            None => self
                .phase()
                .map_or(WorkerDisplayPhase::Connecting, WorkerDisplayPhase::Known),
        }
    }
}

pub enum WorkerUpdate {
    Poll(Result<WorkerStatus, String>),
    Request(PendingCommand),
    Acknowledged(Result<WorkerStatus, String>),
}

impl Reducible for WorkerView {
    type Action = WorkerUpdate;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let mut next = (*self).clone();
        match action {
            WorkerUpdate::Poll(result) => match result {
                Ok(status) => {
                    next.status = Some(status);
                    next.poll_error = None;
                }
                Err(error) => next.poll_error = Some(error),
            },
            WorkerUpdate::Request(command) => {
                next.pending = Some(command);
                next.command_error = None;
            }
            WorkerUpdate::Acknowledged(result) => {
                next.pending = None;
                match result {
                    Ok(status) => {
                        next.status = Some(status);
                        next.poll_error = None;
                    }
                    Err(error) => {
                        next.command_error = Some(error);
                        next.poll_error =
                            Some("Worker status not confirmed by command; refreshing".into());
                    }
                }
            }
        }
        Rc::new(next)
    }
}

pub struct WorkerController {
    pub view: UseReducerHandle<WorkerView>,
    pub request: Callback<WorkerCommand>,
}

#[hook]
pub fn use_worker_controller(service: RefinementService) -> WorkerController {
    let view = use_reducer_eq(WorkerView::default);
    let generation = use_mut_ref(|| 0_u64);
    let in_flight = use_mut_ref(|| false);
    let mounted = use_mut_ref(|| true);
    {
        let service = service.clone();
        let view = view.clone();
        let generation = generation.clone();
        let in_flight = in_flight.clone();
        let mounted = mounted.clone();
        use_effect_with((), move |_| {
            *mounted.borrow_mut() = true;
            let cancelled = Rc::new(Cell::new(false));
            let active = cancelled.clone();
            let live = mounted.clone();
            spawn_local(async move {
                while !active.get() {
                    if !*in_flight.borrow() {
                        let observed = *generation.borrow();
                        let request = service.worker_status();
                        let timeout = TimeoutFuture::new(4000);
                        futures::pin_mut!(request, timeout);
                        let result = match select(request, timeout).await {
                            Either::Left((result, _)) => result.map_err(|error| error.to_string()),
                            Either::Right(_) => {
                                Err("Native worker status request timed out".into())
                            }
                        };
                        if active.get() {
                            break;
                        }
                        if *generation.borrow() == observed && !*in_flight.borrow() {
                            view.dispatch(WorkerUpdate::Poll(result));
                        }
                    }
                    TimeoutFuture::new(750).await;
                }
            });
            move || {
                cancelled.set(true);
                *live.borrow_mut() = false;
            }
        });
    }
    let request = {
        let view = view.clone();
        Callback::from(move |command: WorkerCommand| {
            if *in_flight.borrow() {
                return;
            }
            *in_flight.borrow_mut() = true;
            *generation.borrow_mut() += 1;
            view.dispatch(WorkerUpdate::Request(command.kind()));
            let service = service.clone();
            let view = view.clone();
            let generation = generation.clone();
            let in_flight = in_flight.clone();
            let mounted = mounted.clone();
            spawn_local(async move {
                let call = async {
                    match command {
                        WorkerCommand::Start(config) => service.start(config).await,
                        WorkerCommand::Stop => service.stop().await,
                    }
                };
                let timeout = TimeoutFuture::new(10000);
                futures::pin_mut!(call, timeout);
                let result = match select(call, timeout).await {
                    Either::Left((result, _)) => result.map_err(|error| error.to_string()),
                    Either::Right(_) => Err("Command acknowledgement timed out. The next status check will confirm the actual worker state.".into()),
                };
                *generation.borrow_mut() += 1;
                *in_flight.borrow_mut() = false;
                if *mounted.borrow() {
                    view.dispatch(WorkerUpdate::Acknowledged(result));
                }
            });
        })
    };
    WorkerController { view, request }
}
