use crate::app::Route;
use crate::platform::browser::use_browser_window;
use crate::shared::events::KeyboardShortcut;
use gloo::events::EventListener;
use std::{cell::Cell, rc::Rc};
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_icons::IconData;
use yew_router::Routable;
use zipeek_services::{AppServices, window::*};
use zipeek_ui::{button::IconButton, overlay::*};

#[derive(Clone, PartialEq)]
enum WindowDialog {
    Close(usize),
    Practice,
}

#[derive(Clone, PartialEq)]
pub struct SessionWindowClose {
    requested: bool,
    handled: Callback<()>,
}

impl SessionWindowClose {
    pub fn requested(&self) -> bool {
        self.requested
    }
    pub fn handled(&self) {
        self.handled.emit(());
    }
}

#[derive(Properties, PartialEq)]
pub struct ApplicationWindowsProps {
    pub children: Children,
}

#[function_component(ApplicationWindowsProvider)]
pub fn application_windows_provider(props: &ApplicationWindowsProps) -> Html {
    let services = use_context::<AppServices>().expect("Application services provider is required");
    let window = use_browser_window();
    let close_requested = use_state_eq(|| false);
    let status = use_state_eq(ApplicationWindowStatus::default);
    let notifications = use_context::<zipeek_application::notifications::AppNotifications>()
        .expect("Application notifications provider is required");
    let dialog = use_state_eq(|| None::<WindowDialog>);
    let error = use_state_eq(|| None::<String>);
    {
        let dialog = dialog.clone();
        let error = error.clone();
        let service = services.window();
        let status = status.clone();
        let window = window.clone();
        let close_requested = close_requested.clone();
        use_effect_with((), move |_| {
            let active = Rc::new(Cell::new(true));
            let pending = active.clone();
            let subscriptions = Rc::new(std::cell::RefCell::new(Vec::new()));
            let installed = subscriptions.clone();
            spawn_local(async move {
                let result = async {
                    let revision = Rc::new(Cell::new(0));
                    let next_status = status.clone();
                    let latest = revision.clone();
                    let alive = pending.clone();
                    let updates = service
                        .subscribe::<ApplicationWindowStatus, _>(
                            "zipeek-application-windows",
                            move |result| {
                                if alive.get()
                                    && let Ok(next) = result
                                    && next.revision >= latest.get()
                                {
                                    latest.set(next.revision);
                                    next_status.set(next);
                                }
                            },
                        )
                        .await?;
                    let alive = pending.clone();
                    let invalidations = service
                        .subscribe::<Vec<String>, _>("zipeek-data-changed", move |result| {
                            if alive.get()
                                && let Ok(domains) = result
                            {
                                if domains.iter().any(|domain| {
                                    domain == "learning"
                                        || domain == "sentence_bank"
                                        || domain == "dictionary"
                                }) {
                                    notifications.learning.publish();
                                }
                                if domains.iter().any(|domain| domain == "word_sets") {
                                    notifications.word_sets.publish();
                                }
                            }
                        })
                        .await?;
                    let failures = error.clone();
                    let alive = pending.clone();
                    let window_errors = service
                        .subscribe::<String, _>("zipeek-window-error", move |result| {
                            if alive.get()
                                && let Ok(message) = result
                            {
                                failures.set(Some(message));
                            }
                        })
                        .await?;
                    let next = dialog.clone();
                    let alive = pending.clone();
                    let close = service
                        .subscribe::<usize, _>("zipeek-confirm-close-all", move |result| {
                            if alive.get()
                                && let Ok(count) = result
                            {
                                next.set(Some(WindowDialog::Close(count)));
                            }
                        })
                        .await?;
                    let next = dialog.clone();
                    let alive = pending.clone();
                    let conflict = service
                        .subscribe::<(), _>("zipeek-practice-conflict", move |result| {
                            if alive.get() && result.is_ok() {
                                next.set(Some(WindowDialog::Practice));
                            }
                        })
                        .await?;
                    let alive = pending.clone();
                    let destination = window.clone();
                    let focus = service
                        .subscribe::<String, _>("zipeek-session-focus", move |result| {
                            if alive.get()
                                && let Ok(id) = result
                            {
                                if let Err(error) = destination
                                    .location()
                                    .set_hash(&Route::LocalPracticeSession { id }.to_path())
                                {
                                    log::error!("Cannot focus practice route: {error:?}");
                                }
                            }
                        })
                        .await?;
                    let alive = pending.clone();
                    let exit = service
                        .subscribe::<String, _>("zipeek-session-close", move |result| {
                            if alive.get()
                                && let Ok(id) = result
                            {
                                close_requested.set(true);
                                if let Err(error) = window
                                    .location()
                                    .set_hash(&Route::LocalPracticeSession { id }.to_path())
                                {
                                    log::error!("Cannot open practice exit route: {error:?}");
                                }
                            }
                        })
                        .await?;
                    if pending.get() {
                        *installed.borrow_mut() = vec![
                            updates,
                            invalidations,
                            window_errors,
                            close,
                            conflict,
                            focus,
                            exit,
                        ];
                        let current = service.status().await?;
                        if pending.get() && current.revision >= revision.get() {
                            revision.set(current.revision);
                            status.set(current);
                        }
                    }
                    Ok::<(), zipeek_services::ServiceError>(())
                }
                .await;
                if pending.get()
                    && let Err(failure) = result
                {
                    error.set(Some(failure.to_string()));
                }
            });
            move || {
                active.set(false);
                subscriptions.borrow_mut().clear();
            }
        });
    }
    {
        let window = window.clone();
        let service = services.window();
        let error = error.clone();
        use_effect_with(status.command_key, move |command_key| {
            let command_key = *command_key;
            let listener = EventListener::new(&window, "keydown", move |event| {
                let Some(event) = event.dyn_ref::<web_sys::KeyboardEvent>() else {
                    return;
                };
                if let Some(shortcut) = KeyboardShortcut::application_new_window(event, command_key)
                {
                    shortcut.prevent_default();
                    let service = service.clone();
                    let error = error.clone();
                    spawn_local(async move {
                        if let Err(failure) = service.open_application_window().await {
                            error.set(Some(failure.to_string()));
                        }
                    });
                }
            });
            move || drop(listener)
        });
    }
    let cancel = {
        let dialog = dialog.clone();
        let service = services.window();
        Callback::from(move |()| {
            dialog.set(None);
            let service = service.clone();
            spawn_local(async move {
                if let Err(error) = service.cancel_close().await {
                    log::error!("Cannot cancel window closure: {error}");
                }
            });
        })
    };
    let confirm = {
        let service = services.window();
        let dialog = dialog.clone();
        let error = error.clone();
        Callback::from(move |()| {
            let service = service.clone();
            let error = error.clone();
            let choice = (*dialog).clone();
            dialog.set(None);
            spawn_local(async move {
                let result = match choice {
                    Some(WindowDialog::Close(_)) => service.confirm_application_close().await,
                    Some(WindowDialog::Practice) => service.focus_practice().await,
                    None => Ok(()),
                };
                if let Err(failure) = result {
                    error.set(Some(failure.to_string()));
                }
            });
        })
    };
    let failure = {
        let error = error.clone();
        let dialog = dialog.clone();
        Callback::from(move |_: ModalFailure| {
            dialog.set(None);
            error.set(Some(
                "The application confirmation could not be displayed".into(),
            ));
        })
    };
    let presentation = match &*dialog {
        Some(WindowDialog::Close(count)) => Some(("Close Zipeek?", format!("Closing this window will also close {count} other Zipeek {}.", if *count == 1 { "window" } else { "windows" }), "Close all windows")),
        Some(WindowDialog::Practice) => Some(("Practice session already running", "A practice session is active in another window. Finish or exit that session before starting a new one.".into(), "Switch to session")),
        None => None,
    };
    let close_handled = {
        let close_requested = close_requested.clone();
        Callback::from(move |()| close_requested.set(false))
    };
    let close_context = SessionWindowClose {
        requested: *close_requested,
        handled: close_handled,
    };
    html! {
        <>
            <ContextProvider<SessionWindowClose> context={close_context}>
            <ContextProvider<ApplicationWindowStatus> context={(*status).clone()}>
                <div inert={status.maintenance.is_some()}>
                    {props.children.clone()}
                </div>
            </ContextProvider<ApplicationWindowStatus>>
            </ContextProvider<SessionWindowClose>>
            if let Some(maintenance) = &status.maintenance {
                <div role="status" class="fixed inset-0 z-[210] grid place-items-center bg-canvas p-6 text-ink">
                    <div class="space-y-4 rounded-xl border border-line bg-surface p-6">
                        <p>{&maintenance.description}</p>
                        if maintenance.phase == MaintenancePhase::Recovery { <ResourceRecoveryButton /> }
                    </div>
                </div>
            }
            if let Some((title, description, confirm_label)) = presentation {
                <ConfirmationSurface
                    title={title}
                    description={description}
                    confirm_label={confirm_label}
                    action_presentation={ConfirmationActionPresentation::Labelled}
                    intent={ConfirmationIntent::Neutral}
                    state={OverlayState::Open}
                    on_cancel={cancel}
                    on_confirm={confirm}
                    on_failure={failure}
                ><></></ConfirmationSurface>
            }
            if let Some(message) = &*error {
                <p role="alert" class="fixed bottom-4 left-4 z-[220] max-w-md rounded-lg border border-line bg-surface p-3 text-danger">{message}</p>
            }
        </>
    }
}

#[function_component(NewWindowButton)]
pub fn new_window_button() -> Html {
    let services = use_context::<AppServices>().expect("Application services provider is required");
    let status = use_context::<ApplicationWindowStatus>().unwrap_or_default();
    let pending = use_state_eq(|| false);
    let error = use_state_eq(|| None::<String>);
    let on_open = {
        let service = services.window();
        let pending = pending.clone();
        let error = error.clone();
        Callback::from(move |_: MouseEvent| {
            if *pending {
                return;
            }
            pending.set(true);
            let service = service.clone();
            let pending = pending.clone();
            let error = error.clone();
            spawn_local(async move {
                if let Err(failure) = service.open_application_window().await {
                    error.set(Some(failure.to_string()));
                }
                pending.set(false);
            });
        })
    };
    if !services.window().supports_additional_windows() {
        return Html::default();
    }
    html! {
        <>
            <IconButton
                label="New window"
                title={if status.new_window_shortcut.is_empty() { "New window".to_owned() } else { format!("New window ({})", status.new_window_shortcut) }}
                icon={IconData::LUCIDE_COPY}
                on_click={on_open}
                disabled={*pending || status.closing || status.maintenance.is_some()}
                class="grid size-10 place-items-center rounded-lg text-muted hover:bg-raised hover:text-ink focus-visible:outline-offset-1 disabled:opacity-40"
                width="20px"
                height="20px"
            />
            if let Some(message) = &*error { <span role="alert" class="text-sm text-danger">{message}</span> }
        </>
    }
}

#[function_component(ResourceRecoveryButton)]
fn resource_recovery_button() -> Html {
    let services = use_context::<AppServices>().expect("Application services provider is required");
    let error = use_state_eq(|| None::<String>);
    let on_recover = {
        let service = services.window();
        let error = error.clone();
        Callback::from(move |_: MouseEvent| {
            let service = service.clone();
            let error = error.clone();
            spawn_local(async move {
                if let Err(failure) = service.recover_resources().await {
                    error.set(Some(failure.to_string()));
                }
            });
        })
    };
    html! {
        <>
            <zipeek_ui::button::Button on_click={on_recover}>{"Retry resource recovery"}</zipeek_ui::button::Button>
            if let Some(message) = &*error { <p role="alert">{message}</p> }
        </>
    }
}
