use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use futures::future::{AbortHandle, Abortable};

use gloo::timers::callback::Interval;
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;

use crate::shared::request_lifecycle;
use zipeek_plugin_web::contexts::notifications::use_notification_service;
use zipeek_services::process::ServicePhase;

use super::{
    ServiceConnection, ServiceHandle, ServiceOperation, ServiceTarget, probe, service_label,
    state::{ManagementOperation, MonitorAction, MonitorState},
};

const POLL_TICK_MS: u32 = 5_000;
const HEALTHY_POLL_TICKS: u32 = 6;

fn next_probe_ticks(succeeded: bool, prior_failures: u32) -> (u32, u32) {
    if succeeded {
        (0, HEALTHY_POLL_TICKS)
    } else {
        let failures = prior_failures.saturating_add(1);
        (failures, failures.clamp(1, HEALTHY_POLL_TICKS))
    }
}

#[derive(Default)]
struct ProbeSchedule {
    tick: Cell<u32>,
    next_tick: Cell<u32>,
    failures: Cell<u32>,
}

impl ProbeSchedule {
    fn due(&self) -> bool {
        self.tick.get() >= self.next_tick.get()
    }

    fn advance(&self) {
        self.tick.set(self.tick.get().saturating_add(1));
    }

    fn complete(&self, succeeded: bool) {
        let (failures, delay) = next_probe_ticks(succeeded, self.failures.get());
        self.failures.set(failures);
        self.next_tick.set(self.tick.get().saturating_add(delay));
    }
}

#[hook]
pub(super) fn use_service_handle(target: ServiceTarget, config_epoch: u64) -> ServiceHandle {
    let kind = target.kind;
    let name = kind.name();
    let state = use_reducer(MonitorState::default);
    let notifications = use_notification_service();
    let management_requests = request_lifecycle::use_request_scope();
    {
        let management_requests = management_requests.clone();
        let state = state.clone();
        use_effect_with(target.clone(), move |_| {
            state.dispatch(MonitorAction::Deactivate);
            move || management_requests.invalidate()
        });
    }
    let refresh = {
        let state = state.clone();
        let available = target.available();
        Callback::from(move |(): ()| {
            if available {
                state.dispatch(MonitorAction::Refresh);
            }
        })
    };

    {
        let state = state.clone();
        use_effect_with(
            (
                target.clone(),
                config_epoch,
                state.refresh_epoch,
                state.operation.is_some(),
            ),
            move |(target, _, epoch, busy)| {
                if !target.available() || *busy {
                    return Box::new(|| {}) as Box<dyn FnOnce()>;
                }
                let epoch = *epoch;
                let active = Rc::new(Cell::new(true));
                let in_flight = Rc::new(Cell::new(false));
                let pending = Rc::new(RefCell::new(None::<AbortHandle>));
                let schedule = Rc::new(ProbeSchedule::default());
                let connection = target.connection.clone();
                state.dispatch(MonitorAction::Checking);
                let poll = {
                    let active = active.clone();
                    let in_flight = in_flight.clone();
                    let pending = pending.clone();
                    let schedule = schedule.clone();
                    move || {
                        if !active.get() || !schedule.due() || in_flight.replace(true) {
                            return;
                        }
                        let active = active.clone();
                        let in_flight = in_flight.clone();
                        let pending = pending.clone();
                        let schedule = schedule.clone();
                        let connection = connection.clone();
                        let state = state.clone();
                        let (abort, registration) = AbortHandle::new_pair();
                        *pending.borrow_mut() = Some(abort);
                        spawn_local(async move {
                            let _ = Abortable::new(
                                async {
                                    let (action, succeeded) = match connection {
                                        ServiceConnection::Managed(process) => {
                                            let result = probe::with_timeout(async {
                                                process.status(name).await.map_err(|error| error.to_string())
                                            }).await;
                                            let succeeded = result.is_ok();
                                            (MonitorAction::NativeStatus(epoch, result), succeeded)
                                        }
                                        ServiceConnection::External(endpoint) => {
                                            let result = probe::check(name, &endpoint).await;
                                            let succeeded = result.is_ok();
                                            (MonitorAction::BrowserStatus(epoch, result), succeeded)
                                        }
                                        ServiceConnection::Unavailable => return,
                                    };
                                    if active.get() {
                                        state.dispatch(action);
                                        schedule.complete(succeeded);
                                    }
                                },
                                registration,
                            ).await;
                            pending.borrow_mut().take();
                            in_flight.set(false);
                        });
                    }
                };
                poll();
                let interval = Interval::new(POLL_TICK_MS, move || {
                    schedule.advance();
                    poll();
                });
                Box::new(move || {
                    active.set(false);
                    if let Some(abort) = pending.borrow_mut().take() {
                        abort.abort();
                    }
                    drop(interval);
                }) as Box<dyn FnOnce()>
            },
        );
    }

    let action = |operation: ServiceOperation| {
        let state = state.clone();
        let process = target.managed_process().cloned();
        let notifications = notifications.clone();
        let management_requests = management_requests.clone();
        Callback::from(move |(): ()| {
            let Some(process) = process.clone() else {
                return;
            };
            if state.operation.is_some() {
                return;
            }
            let Some(ticket) = management_requests.try_begin() else {
                return;
            };
            let id = ticket.id();
            state.dispatch(MonitorAction::BeginManagement(ManagementOperation {
                id,
                kind: operation,
            }));
            let state = state.clone();
            let notifications = notifications.clone();
            spawn_local(async move {
                let result = match operation {
                    ServiceOperation::Starting => process.start(name).await,
                    ServiceOperation::Stopping => process.stop(name).await,
                }.map_err(|error| error.to_string());
                if !ticket.complete() {
                    return;
                }
                if result.is_err() || result.as_ref().is_ok_and(|status| status.phase == ServicePhase::Failed) {
                    let label = service_label(kind);
                    let verb = match operation {
                        ServiceOperation::Starting => "start",
                        ServiceOperation::Stopping => "stop",
                    };
                    notifications.error(format!("{label}: failed to {verb}. See service details."));
                }
                state.dispatch(MonitorAction::FinishManagement(id, result));
            });
        })
    };

    ServiceHandle {
        kind,
        status: state.status.clone(),
        availability: state.availability.clone(),
        busy: state.operation.is_some(),
        operation: state.operation.map(|operation| operation.kind),
        error: state.error.clone(),
        access: target.access(),
        start: action(ServiceOperation::Starting),
        stop: action(ServiceOperation::Stopping),
        refresh,
    }
}
