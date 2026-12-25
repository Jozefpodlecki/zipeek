use uuid::Uuid;
use wasm_bindgen_futures::spawn_local;
use zipeek_ui::button::*;
use zipeek_ui::typography::Typography;

use std::{cell::Cell, rc::Rc};

use gloo::timers::callback::Interval;
use yew::prelude::*;
use zipeek_db::wasm::PersonalPersistenceSimulator;

use super::state::*;
use crate::platform::performance_clock::use_performance_clock;
use crate::platform::service_hooks::use_database_service;

#[function_component(PersistenceSimulator)]
pub fn persistence_simulator() -> Html {
    let database_service = use_database_service();
    let state = use_reducer_eq(SimulationState::default);
    let clock = use_performance_clock();
    let mounted = use_mut_ref(|| true);
    {
        let mounted = mounted.clone();
        use_effect_with((), move |_| move || *mounted.borrow_mut() = false);
    }
    let in_flight = use_mut_ref(|| false);
    {
        let state = state.clone();
        let in_flight = in_flight.clone();
        let database = database_service.clone();
        let run_id = state.run_id.clone();
        let completed = state.completed;
        let started_at = state.started_at;
        let clock = clock.clone();
        let running = state.phase == SimulationPhase::Running;
        use_effect_with((running, completed, run_id.clone()), move |_| {
            let alive = Rc::new(Cell::new(true));
            let interval = if running && completed < 10 && !run_id.is_empty() {
                let state = state.clone();
                let in_flight = in_flight.clone();
                let database = database.clone();
                let alive = alive.clone();
                let clock = clock.clone();
                Some(Interval::new(5_000, move || {
                    if !alive.get() || *in_flight.borrow() {
                        return;
                    }
                    *in_flight.borrow_mut() = true;
                    state.dispatch(SimulationAction::CycleStarted { id: run_id.clone() });
                    let started = clock.now_ms();
                    let clock = clock.clone();
                    let state = state.clone();
                    let in_flight = in_flight.clone();
                    let database = database.clone();
                    let run_id = run_id.clone();
                    let alive = alive.clone();
                    let cycle = completed + 1;
                    spawn_local(async move {
                        let result = match database.personal_database() {
                            Ok(database) => PersonalPersistenceSimulator::new(database)
                                .save_and_verify(&run_id, cycle)
                                .await
                                .map_err(|error| error.to_string()),
                            Err(error) => Err(error.to_string()),
                        }
                        .map(|checkpoint| checkpoint.revision);
                        *in_flight.borrow_mut() = false;
                        if !alive.get() {
                            return;
                        }
                        state.dispatch(SimulationAction::CycleFinished {
                            id: run_id,
                            cycle,
                            result,
                            elapsed: clock.now_ms() - started,
                            total_elapsed: clock.now_ms() - started_at,
                        });
                    });
                }))
            } else {
                None
            };
            move || {
                alive.set(false);
                drop(interval);
            }
        });
    }
    let on_start = {
        let state = state.clone();
        let clock = clock.clone();
        Callback::from(move |_: MouseEvent| {
            state.dispatch(SimulationAction::Start {
                id: Uuid::now_v7().to_string(),
                at: clock.now_ms(),
            });
        })
    };
    let on_stop = {
        let state = state.clone();
        Callback::from(move |_: MouseEvent| state.dispatch(SimulationAction::Stop))
    };
    let on_verify = {
        let database = database_service.clone();
        let state = state.clone();
        let verification_id = state.verification_id.wrapping_add(1);
        let mounted = mounted.clone();
        Callback::from(move |_: MouseEvent| {
            state.dispatch(SimulationAction::VerifyStarted);
            let database = database.clone();
            let state = state.clone();
            let mounted = mounted.clone();
            spawn_local(async move {
                let result = match database.personal_database() {
                    Ok(database) => PersonalPersistenceSimulator::new(database)
                        .verify_latest()
                        .await
                        .map_err(|error| error.to_string()),
                    Err(error) => Err(error.to_string()),
                }
                .map(|record| match record {
                    Some(value) => format!(
                        "Persisted run {} restored at revision {}/10",
                        value.run_id, value.revision
                    ),
                    None => "No simulator checkpoint has been saved".to_owned(),
                });
                if *mounted.borrow() {
                    state.dispatch(SimulationAction::VerifyFinished {
                        verification_id,
                        result,
                    });
                }
            });
        })
    };
    let running = state.phase == SimulationPhase::Running;
    html! {
        <div
            class="mt-5 border-t border-line pt-4"
            data-persistence-simulator=""
        >
            <h4 class={Typography::Heading.class()}>{"Persistence simulator"}</h4>
            <p class="mt-1 text-xs text-muted">
                {"10 cycles, 5 seconds apart. No learner scores are changed."}
            </p>
            <div class="mt-3 flex flex-wrap gap-2">
                <Button
                    variant={ButtonVariant::CompactPrimary}
                    on_click={on_start}
                    disabled={running || state.busy || state.verifying}
                >
                    {"Start"}
                </Button>
                <Button
                    variant={ButtonVariant::CompactOutline}
                    on_click={on_stop}
                    disabled={!running}
                >
                    {"Stop"}
                </Button>
                <Button
                    variant={ButtonVariant::CompactOutline}
                    disabled={running || state.busy || state.verifying}
                    on_click={on_verify}
                >
                    {"Verify"}
                </Button>
            </div>
            <p
                class="mt-2 text-sm"
                role="status"
            >{format!("{} · {} / 10", match &state.phase {
                SimulationPhase::Running => "Running",
                SimulationPhase::Idle => "Idle",
                SimulationPhase::Stopped => "Stopped",
                SimulationPhase::Completed => "Completed",
                SimulationPhase::Failed => "Failed",
            }, state.completed)}</p>
            <ul
                class="mt-2 space-y-1 text-xs"
                aria-label="Persistence simulation results"
            >
                {for state.logs.iter().map(|entry| html! {
                    <li class="break-words">
                        {entry}
                    </li>
                })}
            </ul>
            {match &state.verification {
                Some(Ok(message)) => html! {
                    <p
                        class="mt-2 text-sm"
                        role="status"
                    >
                        {message}
                    </p>
                },
                Some(Err(message)) => html! {
                    <p
                        class="mt-2 text-sm text-danger"
                        role="alert"
                    >
                        {format!("Persistence verification failed: {message}")}
                    </p>
                },
                None => Html::default(),
            }}
        </div>
    }
}
