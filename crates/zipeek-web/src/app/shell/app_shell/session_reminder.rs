use crate::platform::service_hooks::use_database_service;
use crate::practice::*;
use zipeek_application::practice::session::PracticeSession;
use zipeek_plugin_web::contexts::notifications::use_notification_bus;
use zipeek_services::{AppServices, window::ApplicationWindowStatus};
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::IconButton;
use zipeek_ui::progress::LinearProgress;

use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use yew_router::prelude::*;

use crate::app::routing::Route;

#[derive(Properties, PartialEq)]
pub struct SessionReminderProps {
    pub route: Option<Route>,
    pub drawer_expanded: bool,
}

#[derive(Clone, PartialEq, Eq)]
enum ReminderIdentity {
    Session(String),
    InvalidRecords,
    InventoryFailure,
}

#[derive(Clone, Default, PartialEq)]
struct ReminderInventory {
    stored: Option<PracticeSession>,
    warning: Option<String>,
    invalid_records: usize,
}

impl ReminderInventory {
    fn identity(&self) -> Option<ReminderIdentity> {
        if let Some(session) = &self.stored {
            Some(ReminderIdentity::Session(session.id.to_string()))
        } else if self.invalid_records > 0 {
            Some(ReminderIdentity::InvalidRecords)
        } else if self.warning.is_some() {
            Some(ReminderIdentity::InventoryFailure)
        } else {
            None
        }
    }
}

fn reminder_inventory(
    result: &Result<PracticeSessionInventory, PracticeSessionError>,
) -> ReminderInventory {
    match result {
        Ok(inventory) => ReminderInventory {
            stored: inventory.sessions.first().cloned(),
            warning: (inventory.invalid_records > 0).then(|| {
                format!(
                    "{} saved session(s) expired. Discard to start again.",
                    inventory.invalid_records,
                )
            }),
            invalid_records: inventory.invalid_records,
        },
        Err(error) => ReminderInventory {
            stored: None,
            warning: Some(format!("Could not check saved practice: {error:?}")),
            invalid_records: 0,
        },
    }
}

fn progress_percent(current: usize, total: usize) -> usize {
    if total == 0 {
        return 0;
    }
    current.min(total).saturating_mul(100) / total
}

#[function_component(SessionReminder)]
pub fn session_reminder(props: &SessionReminderProps) -> Html {
    let store = use_practice_session_store();
    let database = use_database_service();
    let notifications = use_notification_bus().learning;
    let inventory_snapshot = use_practice_session_inventory();
    let inventory = reminder_inventory(inventory_snapshot.result.as_ref());
    let services = use_context::<AppServices>().expect("Application services provider is required");
    let window_status = use_context::<ApplicationWindowStatus>().unwrap_or_default();
    let running = inventory
        .stored
        .as_ref()
        .is_some_and(|session| window_status.session_id.as_deref() == Some(session.id.as_str()));
    let dismissed = use_state(|| None::<ReminderIdentity>);
    let error = use_state(|| None::<String>);

    let current_reminder = inventory.identity();
    let in_session = matches!(
        props.route.as_ref(),
        Some(Route::LocalPracticeSession { .. })
    );
    {
        let pending = inventory
            .stored
            .as_ref()
            .filter(|session| {
                !running && !in_session && session.submits_incrementally() && session.current > 0
            })
            .map(|session| (session.id.to_string(), session.current));
        let store = store.clone();
        let database = database.clone();
        let notifications = notifications.clone();
        let error = error.clone();
        use_effect_with(pending, move |pending| {
            if let Some((id, _)) = pending {
                let id = id.clone();
                spawn_local(async move {
                    match store.flush_history(&id, database, &notifications).await {
                        Ok(_) | Err(PracticeSessionError::NotFound) => error.set(None),
                        Err(failure) => {
                            error.set(Some(format!("Pending learning evidence: {failure}")))
                        }
                    }
                });
            }
            || ()
        });
    }
    if in_session
        || matches!(props.route.as_ref(), Some(Route::PracticeSetup))
        || (current_reminder.is_some() && *dismissed == current_reminder)
    {
        return Html::default();
    }
    if inventory.stored.is_none() && inventory.warning.is_none() {
        return Html::default();
    }

    let completed = inventory
        .stored
        .as_ref()
        .is_some_and(PracticeSession::is_completed);
    let focus_session = {
        let service = services.window();
        let error = error.clone();
        Callback::from(move |_: MouseEvent| {
            let service = service.clone();
            let error = error.clone();
            spawn_local(async move {
                if let Err(failure) = service.focus_practice().await {
                    error.set(Some(failure.to_string()));
                }
            });
        })
    };
    let resume = inventory
        .stored
        .as_ref()
        .map(|session| Route::LocalPracticeSession {
            id: session.id.to_string(),
        });

    let progress = inventory.stored.as_ref().and_then(|session| {
        if session.session_mode.is_endless() || session.steps.is_empty() {
            return None;
        }
        let current = session.current.min(session.steps.len());
        Some((
            current,
            session.steps.len(),
            progress_percent(current, session.steps.len()),
        ))
    });

    let on_remove_session = {
        let inventory = inventory.clone();
        let error = error.clone();
        let refresh = inventory_snapshot.refresh.clone();
        let store = store.clone();
        Callback::from(move |_: MouseEvent| {
            let Some(expected) = inventory.stored.clone() else {
                return;
            };
            let store = store.clone();
            let refresh = refresh.clone();
            let error = error.clone();
            let database = database.clone();
            let notifications = notifications.clone();
            spawn_local(async move {
                match store
                    .discard_with_history(&expected, database, &notifications)
                    .await
                {
                    Ok(()) => {
                        error.set(None);
                    }
                    Err(failure) => {
                        error.set(Some(format!(
                            "Could not remove the saved session: {failure:?}"
                        )));
                    }
                }
                refresh.emit(());
            });
        })
    };

    let on_clear_invalid = {
        let error = error.clone();
        let refresh = inventory_snapshot.refresh.clone();
        let store = store.clone();
        Callback::from(move |_: MouseEvent| {
            let store = store.clone();
            let refresh = refresh.clone();
            let error = error.clone();
            spawn_local(async move {
                match store.clear_invalid_sessions().await {
                    Ok(_) => {
                        error.set(None);
                        refresh.emit(());
                    }
                    Err(failure) => {
                        error.set(Some(format!(
                            "Could not remove broken saved sessions: {failure:?}"
                        )));
                    }
                }
            });
        })
    };

    let on_dismiss = {
        let dismissed = dismissed.clone();
        let reminder = current_reminder.clone();
        Callback::from(move |_: MouseEvent| dismissed.set(reminder.clone()))
    };

    let icon_button_classes = "flex size-8 shrink-0 items-center justify-center rounded-lg border border-line bg-surface text-ink transition hover:bg-raised focus-visible:outline focus-visible:outline-2 focus-visible:outline-accent";

    html! {
        <aside
            data-unfinished-session=""
            aria-label="Saved practice session"
            class={classes!("fixed", "left-3", "bottom-3", "z-50", "w-[min(18.75rem,calc(100vw-1.5rem))]", "rounded-xl", "border", "border-line", "bg-surface", "p-3", "shadow-lg", if props.drawer_expanded { "md:left-[calc(15rem+0.75rem)]" } else { "md:left-[calc(4.5rem+0.75rem)]" })}
        >
            <div class="flex items-center gap-2">
                <Icon
                    data={IconData::LUCIDE_PAUSE}
                    width="15px"
                    height="15px"
                    class="text-muted"
                />
                <h2 class="flex-1 text-sm font-medium text-ink">
                    {if running { "Practice running" } else if completed { "Practice complete" } else if inventory.stored.is_some() { "Practice paused" } else { "Practice session expired" }}
                </h2>
                <IconButton
                    label="Dismiss session reminder"
                    title="Dismiss"
                    on_click={on_dismiss}
                    class="flex size-6 shrink-0 items-center justify-center rounded-lg text-muted transition hover:bg-raised hover:text-ink focus-visible:outline focus-visible:outline-2 focus-visible:outline-accent"
                    icon={IconData::LUCIDE_X}
                    width="14"
                    height="14"
                />
            </div>

            {if let Some(message) = &inventory.warning {
                html! {
                    <p
                        role="alert"
                        class="mt-2 text-xs"
                        data-practice-recovery-warning=""
                    >
                        {message}
                    </p>
                }
            } else {
                Html::default()
            }}

            <div class="mt-2 flex items-center gap-2">
                {if let Some((current, total, percent)) = progress {
                    let count = format!("{current} / {total}");
                    html! {
                        <div class="min-w-0 flex-1 space-y-1">
                            <div class="flex items-center justify-between gap-1 text-xs">
                                <span class="text-muted">{"Progress"}</span>
                                <span class="font-medium tabular-nums text-ink">{count}</span>
                            </div>
                            <LinearProgress
                                class="h-1.5 overflow-hidden rounded-full bg-raised border border-line"
                                label="Practice progress"
                                maximum={total.to_string()}
                                value={current.to_string()}
                                value_text={format!("{current} of {total} exercises completed")}
                                data={DataAttributes::default().with("data-practice-reminder-progress", "")}
                            >
                                <div
                                    class="h-full rounded-full bg-accent transition-[width] duration-300 motion-reduce:transition-none"
                                    style={format!("width: {percent}%")}
                                />
                            </LinearProgress>
                        </div>
                    }
                } else if inventory.stored.is_some() {
                    html! {
                        <div class="min-w-0 flex-1 text-xs font-medium text-muted">
                            {"Endless practice"}
                        </div>
                    }
                } else {
                    Html::default()
                }}
                {if running { html! {
                    <IconButton label="Switch to session" title="Switch to session" on_click={focus_session} icon={IconData::LUCIDE_PLAY} class="inline-flex size-8 shrink-0 items-center justify-center rounded-lg bg-brand-action text-white" />
                } } else if let Some(resume) = resume {
                    html! {
                        <Link<Route>
                            to={resume}
                            classes="inline-flex size-8 shrink-0 items-center justify-center rounded-lg bg-brand-action text-white transition hover:brightness-110 focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-brand-action"
                        >
                            <Icon
                                data={IconData::LUCIDE_PLAY}
                                width="16"
                                height="16"
                            />
                            <span class="sr-only">{if completed { "View practice results" } else { "Resume practice" }}</span>
                        </Link<Route>>
                    }
                } else {
                    Html::default()
                }}
                {if inventory.stored.is_some() && !running {
                    html! {
                        <IconButton
                            on_click={on_remove_session.clone()}
                            class={icon_button_classes}
                            title="Delete saved session"
                            label="Delete saved session"
                            data={DataAttributes::default().with("data-practice-recovery-discard", "")}
                            icon={IconData::LUCIDE_TRASH_2}
                            width="16"
                            height="16"
                        />
                    }
                } else {
                    Html::default()
                }}
                {if inventory.invalid_records == 0 && inventory.stored.is_none() && inventory.warning.is_some() {
                    let refresh = inventory_snapshot.refresh.clone();
                    let onclick = Callback::from(move |_: MouseEvent| refresh.emit(()));
                    html! {
                        <IconButton
                            on_click={onclick}
                            title="Retry storage check"
                            label="Retry storage check"
                            class={icon_button_classes}
                            icon={IconData::LUCIDE_REFRESH_CW}
                            width="16"
                            height="16"
                        />
                    }
                } else { Html::default() }}
                {if inventory.invalid_records > 0 {
                    html! {
                        <>
                            <IconButton
                                on_click={on_clear_invalid.clone()}
                                class={icon_button_classes}
                                title="Discard expired sessions"
                                label="Discard expired sessions"
                                data={DataAttributes::default().with("data-practice-recovery-clear-invalid", "")}
                                icon={IconData::LUCIDE_TRASH_2}
                                width="16"
                                height="16"
                            />
                        </>
                    }
                } else {
                    Html::default()
                }}
            </div>

            {if let Some(message) = &*error {
                html! { <p role="alert" class="mt-2 text-xs">{message}</p> }
            } else {
                Html::default()
            }}
        </aside>
    }
}
