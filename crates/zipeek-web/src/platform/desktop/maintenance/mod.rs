use web_sys::HtmlElement;
use yew::create_portal;
use zipeek_services::ServiceError;
mod models;
mod progress;
mod state;
mod updates;

pub use models::ModelDownloads;
pub use updates::{AppUpdateSettings, UpdateNotice};

use crate::platform::browser::use_browser_document;
use crate::platform::service_hooks::{use_is_desktop, use_native_maintenance};
use crate::practice::use_practice_session_store;
use std::{cell::Cell, rc::Rc};

use gloo::timers::callback::Interval;
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_router::prelude::use_route;
use zipeek_services::maintenance::{MaintenanceAction, UpdatePhase};

use crate::app::Route;
use state::{Action, MaintenanceState};

#[derive(Clone, PartialEq)]
pub struct MaintenanceContext {
    pub state: UseReducerHandle<MaintenanceState>,
    pub act: Callback<MaintenanceAction>,
    pub later: Callback<MouseEvent>,
}

#[hook]
fn use_maintenance() -> MaintenanceContext {
    use_context::<MaintenanceContext>().expect("MaintenanceProvider must wrap the desktop shell")
}

#[derive(Properties, PartialEq)]
pub struct Props {
    pub children: Children,
}

#[function_component(MaintenanceProvider)]
pub fn maintenance_provider(props: &Props) -> Html {
    let cap_document = use_browser_document();
    let cap_is_desktop = use_is_desktop();
    let cap_native_maintenance = use_native_maintenance();
    let cap_practice_sessions = use_practice_session_store();
    let state = use_reducer(MaintenanceState::default);
    let active = use_mut_ref(|| Rc::new(Cell::new(true)));
    let generation = use_mut_ref(|| Rc::new(Cell::new(0u64)));
    let pending = use_mut_ref(|| Rc::new(Cell::new(false)));
    let route = use_route::<Route>();
    {
        let state = state.clone();
        let enabled = cap_is_desktop;
        let service = cap_native_maintenance.clone();
        let active = active.borrow().clone();
        let generation = generation.borrow().clone();
        let pending = pending.borrow().clone();
        use_effect_with((), move |_| {
            let polling = Rc::new(Cell::new(false));
            let started = Rc::new(Cell::new(false));
            let poll_active = active.clone();
            let poll = Rc::new(move || {
                if !enabled || !poll_active.get() || pending.get() || polling.replace(true) {
                    return;
                }
                let service = service.clone();
                let state = state.clone();
                let active = poll_active.clone();
                let polling = polling.clone();
                let generation = generation.clone();
                let ticket = generation.get();
                let started = started.clone();
                spawn_local(async move {
                    let result = async {
                        let update = service.update_status().await?;
                        if active.get() && ticket == generation.get() {
                            state.dispatch(Action::Update(update.clone()));
                            if !started.replace(true) && update.phase == UpdatePhase::Idle {
                                service.act(MaintenanceAction::Check).await?;
                            }
                        }
                        let models = service.models().await?;
                        if active.get() && ticket == generation.get() {
                            state.dispatch(Action::Snapshot(update, models));
                        }
                        Ok::<_, ServiceError>(())
                    }
                    .await;
                    polling.set(false);
                    if active.get()
                        && ticket == generation.get()
                        && let Err(error) = result
                    {
                        state.dispatch(Action::PollFailed(error.to_string()));
                    }
                });
            });
            poll();
            let tick = poll.clone();
            let interval = enabled.then(|| Interval::new(1000, move || tick()));
            move || {
                active.set(false);
                drop(interval);
            }
        });
    }

    let act = {
        let state = state.clone();
        let service = cap_native_maintenance.clone();
        let store = cap_practice_sessions.clone();
        let active = active.borrow().clone();
        let pending = pending.borrow().clone();
        let generation = generation.borrow().clone();
        let enabled = cap_is_desktop;
        Callback::from(move |action: MaintenanceAction| {
            if !enabled || pending.replace(true) {
                return;
            }
            if action == MaintenanceAction::InstallUpdate {
                let safety = if route != Some(Route::Settings) {
                    Err(
                        "Open Settings and finish your current activity before installing."
                            .to_owned(),
                    )
                } else {
                    store.recoverable_sessions().map_err(|error| format!("Could not verify saved practice: {error:?}"))
                        .and_then(|inventory| {
                            if inventory.invalid_records > 0 || inventory.sessions.iter().any(|session| session.is_completed()) {
                                Err("Resolve saved practice errors and finish saving completed results before installing.".to_owned())
                            } else { Ok(()) }
                        })
                };
                if let Err(error) = safety {
                    pending.set(false);
                    state.dispatch(Action::End(Some(error)));
                    return;
                }
            }
            generation.set(generation.get().wrapping_add(1));
            state.dispatch(Action::Begin(action.clone()));
            let state = state.clone();
            let service = service.clone();
            let active = active.clone();
            let pending = pending.clone();
            spawn_local(async move {
                let result = service.act(action).await;
                pending.set(false);
                if active.get() {
                    state.dispatch(Action::End(result.err().map(|e| e.to_string())));
                }
            });
        })
    };
    let later = {
        let state = state.clone();
        Callback::from(move |_| state.dispatch(Action::Later))
    };
    let installing = state.pending == Some(MaintenanceAction::InstallUpdate)
        || state
            .update
            .as_ref()
            .is_some_and(|u| matches!(u.phase, UpdatePhase::Preparing | UpdatePhase::Installing));
    let status_panel = use_node_ref();
    {
        let status_panel = status_panel.clone();
        use_effect_with(installing, move |installing| {
            if *installing && let Some(panel) = status_panel.cast::<HtmlElement>() {
                let _ = panel.focus();
            }
            || ()
        });
    }
    let context = MaintenanceContext { state, act, later };
    let surface = if installing {
        html! {
            <div ref={status_panel} tabindex="-1" class="fixed inset-0 z-[210] grid place-items-center bg-canvas p-6 text-ink focus:outline-none" role="status" aria-live="polite" data-app-update-installing="">
                <div class="loading-panel"><span class="loading-spinner" aria-hidden="true" /><p>{"Preparing the update"}</p><p>{"Stopping local services and checking the installer. Please keep Zipeek open."}</p></div>
            </div>
        }
    } else {
        html! { <UpdateNotice /> }
    };
    let body = cap_document
        .body()
        .expect("The application document must have a body");
    let surface = create_portal(surface, body.into());
    html! {
        <ContextProvider<MaintenanceContext> {context}>
            if !installing {
                {props.children.clone()}
            }
            {surface}
        </ContextProvider<MaintenanceContext>>
    }
}

fn bytes(value: u64) -> String {
    if value >= 1024 * 1024 * 1024 {
        format!("{:.2} GiB", value as f64 / (1024.0 * 1024.0 * 1024.0))
    } else {
        format!("{:.1} MiB", value as f64 / (1024.0 * 1024.0))
    }
}

const BUTTON: &str = "inline-flex min-h-10 items-center justify-center gap-2 rounded-lg border border-line bg-raised px-3 py-2 text-sm font-medium text-ink hover:bg-accent-soft focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent disabled:cursor-theme-disabled disabled:opacity-50";
