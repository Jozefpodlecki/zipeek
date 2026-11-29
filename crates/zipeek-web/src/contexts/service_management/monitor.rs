use std::cell::RefCell;

use std::{cell::Cell, rc::Rc};

use futures::future::{AbortHandle, Abortable};

use gloo::timers::callback::Interval;
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;

use crate::{hooks::use_app_environment, services::image_generation};

use zipeek_services::process::{ProcessService, ServiceStatus};

use super::{
    ServiceHandle, ServiceOperation, probe,
    state::{MonitorAction, MonitorState},
};

const POLL_TICK_MS: u32 = 5_000;
const HEALTHY_POLL_TICKS: u32 = 6;

pub(super) fn next_probe_ticks(succeeded: bool, prior_failures: u32) -> (u32, u32) {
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
pub(super) fn use_service_handle(
    name: &'static str,
    managed: bool,
    endpoint: String,
    config_epoch: u64,
    process: ProcessService,
) -> ServiceHandle {
    let state = use_reducer(MonitorState::default);
    let refresh = {
        let state = state.clone();
        Callback::from(move |(): ()| state.dispatch(MonitorAction::Refresh))
    };

    {
        let state = state.clone();
        let process = process.clone();
        use_effect_with(
            (managed, endpoint, config_epoch, state.refresh_epoch),
            move |(managed, endpoint, _, _)| {
                let active = Rc::new(Cell::new(true));
                let in_flight = Rc::new(Cell::new(false));
                let pending = Rc::new(RefCell::new(None::<AbortHandle>));
                let schedule = Rc::new(ProbeSchedule::default());
                let managed = *managed;
                let endpoint = endpoint.clone();
                let process = process.clone();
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
                        let endpoint = endpoint.clone();
                        let process = process.clone();
                        let state = state.clone();
                        let (abort, registration) = AbortHandle::new_pair();
                        *pending.borrow_mut() = Some(abort);
                        spawn_local(async move {
                            let _ = Abortable::new(
                                async {
                                    if managed {
                                        let result = probe::with_timeout(async {
                                            process
                                                .status(name)
                                                .await
                                                .map_err(|error| error.to_string())
                                        })
                                        .await;
                                        if active.get() {
                                            let succeeded = result.is_ok();
                                            state.dispatch(MonitorAction::NativeStatus(result));
                                            schedule.complete(succeeded);
                                        }
                                    } else {
                                        let result = probe::check(name, &endpoint).await;
                                        if active.get() {
                                            let succeeded = result.is_ok();
                                            state.dispatch(MonitorAction::BrowserStatus(result));
                                            schedule.complete(succeeded);
                                        }
                                    }
                                },
                                registration,
                            )
                            .await;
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
                move || {
                    active.set(false);
                    if let Some(abort) = pending.borrow_mut().take() {
                        abort.abort();
                    }
                    drop(interval);
                }
            },
        );
    }

    let action = |start: bool| {
        let state = state.clone();
        let process = process.clone();
        Callback::from(move |(): ()| {
            let process = process.clone();
            if !managed || state.busy {
                return;
            }
            state.dispatch(MonitorAction::BeginManagement(if start {
                ServiceOperation::Starting
            } else {
                ServiceOperation::Stopping
            }));
            let state = state.clone();
            spawn_local(async move {
                let result = if start {
                    process.start(name).await
                } else {
                    process.stop(name).await
                }
                .map_err(|error| error.to_string());
                state.dispatch(MonitorAction::FinishManagement(result));
            });
        })
    };

    ServiceHandle {
        name,
        status: state.status.clone(),
        availability: state.availability.clone(),
        busy: state.busy,
        operation: state.operation,
        error: state.error.clone(),
        managed,
        start: action(true),
        stop: action(false),
        refresh,
    }
}

#[cfg(test)]
mod schedule_tests {
    use super::ProbeSchedule;

    #[test]
    fn failure_backoff_and_success_reset_keep_the_original_poll_policy() {
        let schedule = ProbeSchedule::default();
        assert!(schedule.due());
        schedule.complete(false);
        assert!(!schedule.due());
        schedule.advance();
        assert!(schedule.due());
        schedule.complete(false);
        schedule.advance();
        assert!(!schedule.due());
        schedule.advance();
        assert!(schedule.due());
        schedule.complete(true);
        for _ in 0..5 {
            schedule.advance();
            assert!(!schedule.due());
        }
        schedule.advance();
        assert!(schedule.due());
    }
}
