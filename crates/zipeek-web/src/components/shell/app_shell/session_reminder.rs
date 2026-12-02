use crate::services::practice_session_store::inventory::PracticeSessionInventory;

use yew::prelude::*;
use yew_icons::{Icon, IconData};
use yew_router::prelude::Link;

use crate::{
    hooks::{use_practice_session_inventory, use_practice_session_store},
    route::Route,
    services::practice_session_store::{PracticeSession, PracticeSessionError},
};

#[derive(Properties, PartialEq)]
pub(super) struct SessionReminderProps {
    pub route: Option<Route>,
    pub drawer_expanded: bool,
}

fn reminder_identity(session_id: Option<&str>, has_warning: bool) -> Option<String> {
    session_id
        .map(|id| format!("session:{id}"))
        .or_else(|| has_warning.then(|| "invalid-records".to_owned()))
}

#[derive(Clone, Default, PartialEq)]
struct ReminderInventory {
    stored: Option<PracticeSession>,
    warning: Option<String>,
    invalid_records: usize,
}

fn reminder_inventory(
    result: &Result<PracticeSessionInventory, PracticeSessionError>,
) -> ReminderInventory {
    match result {
        Ok(inventory) => ReminderInventory {
            stored: inventory.sessions.first().cloned(),
            warning: (inventory.invalid_records > 0).then(|| format!(
                "{} saved practice record(s) could not be restored. The records were not deleted.",
                inventory.invalid_records,
            )),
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
pub(super) fn session_reminder(props: &SessionReminderProps) -> Html {
    let store = use_practice_session_store();
    let inventory_snapshot = use_practice_session_inventory();
    let inventory = reminder_inventory(inventory_snapshot.result.as_ref());
    let dismissed = use_state(|| None::<String>);
    let error = use_state(|| None::<String>);

    let current_reminder = reminder_identity(
        inventory.stored.as_ref().map(|session| session.id.as_str()),
        inventory.warning.is_some(),
    );
    let in_session = matches!(
        props.route.as_ref(),
        Some(Route::LocalPracticeSession { .. })
    );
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
    let resume = inventory
        .stored
        .as_ref()
        .map(|session| Route::LocalPracticeSession {
            id: session.id.clone(),
        });

    let progress = inventory.stored.as_ref().and_then(|session| {
        if session.session_mode.is_endless() || session.steps.is_empty() {
            return None;
        }
        let current = session.current.min(session.steps.len());
        Some((current, session.steps.len(), progress_percent(current, session.steps.len())))
    });

    let on_remove_session = {
        let inventory = inventory.clone();
        let error = error.clone();
        let refresh = inventory_snapshot.refresh.clone();
        let store = store.clone();
        Callback::from(move |_: MouseEvent| {
            let Some(id) = inventory.stored.as_ref().map(|session| session.id.clone()) else {
                return;
            };
            match store.discard(&id) {
                Ok(()) => {
                    error.set(None);
                    refresh.emit(());
                }
                Err(failure) => {
                    error.set(Some(format!(
                        "Could not remove the saved session: {failure:?}"
                    )));
                }
            }
        })
    };

    let on_clear_invalid = {
        let error = error.clone();
        let refresh = inventory_snapshot.refresh.clone();
        let store = store.clone();
        Callback::from(move |_: MouseEvent| match store.clear_invalid_sessions() {
            Ok(_) => {
                error.set(None);
                refresh.emit(());
            }
            Err(failure) => {
                error.set(Some(format!(
                    "Could not remove broken saved sessions: {failure:?}"
                )));
            }
        })
    };

    let on_reload = {
        let refresh = inventory_snapshot.refresh.clone();
        Callback::from(move |_: MouseEvent| refresh.emit(()))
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
                <Icon data={IconData::LUCIDE_PAUSE} width="15px" height="15px" class="text-muted" />
                <h2 class="flex-1 text-sm font-medium text-ink">
                    {if completed { "Practice complete" } else if inventory.stored.is_some() { "Practice paused" } else { "Saved practice" }}
                </h2>
                <button
                    type="button"
                    aria-label="Dismiss session reminder"
                    title="Dismiss"
                    onclick={on_dismiss}
                    class="flex size-6 shrink-0 items-center justify-center rounded-lg text-muted transition hover:bg-raised hover:text-ink focus-visible:outline focus-visible:outline-2 focus-visible:outline-accent"
                >
                    <Icon data={IconData::LUCIDE_X} width="14" height="14" />
                </button>
            </div>

            {if let Some(message) = &inventory.warning {
                html! { <p role="alert" class="mt-2 text-xs" data-practice-recovery-warning="">{message}</p> }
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
                            <div class="h-1.5 overflow-hidden rounded-full bg-raised border border-line"
                                role="progressbar" aria-label="Practice progress" aria-valuemin="0"
                                aria-valuemax={total.to_string()} aria-valuenow={current.to_string()}
                                aria-valuetext={format!("{current} of {total} exercises completed")} data-practice-reminder-progress="">
                                <div class="h-full rounded-full bg-accent transition-[width] duration-300 motion-reduce:transition-none" style={format!("width: {percent}%")} />
                            </div>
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
                {if let Some(resume) = resume {
                    html! {
                        <Link<Route>
                            to={resume}
                            classes="inline-flex size-8 shrink-0 items-center justify-center rounded-lg bg-brand-action text-white transition hover:brightness-110 focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-brand-action"
                        >
                            <Icon data={IconData::LUCIDE_PLAY} width="16" height="16" />
                            <span class="sr-only">{if completed { "View practice results" } else { "Resume practice" }}</span>
                        </Link<Route>>
                    }
                } else {
                    Html::default()
                }}
                {if inventory.stored.is_some() {
                    html! {
                        <button
                            type="button"
                            onclick={on_remove_session.clone()}
                            class={icon_button_classes}
                            title="Delete saved session"
                            aria-label="Delete saved session"
                            data-practice-recovery-discard=""
                        >
                            <Icon data={IconData::LUCIDE_TRASH_2} width="16" height="16" />
                        </button>
                    }
                } else {
                    Html::default()
                }}
                {if inventory.invalid_records > 0 {
                    html! {
                        <>
                            <button
                                type="button"
                                onclick={on_reload.clone()}
                                class={icon_button_classes}
                                title="Retry checking saved sessions"
                                aria-label="Retry checking saved sessions"
                                data-practice-recovery-refresh=""
                            >
                                <Icon data={IconData::LUCIDE_REFRESH_CW} width="16" height="16" />
                            </button>
                            <button
                                type="button"
                                onclick={on_clear_invalid.clone()}
                                class={icon_button_classes}
                                title="Delete broken saved sessions"
                                aria-label="Delete broken saved sessions"
                                data-practice-recovery-clear-invalid=""
                            >
                                <Icon data={IconData::LUCIDE_TRASH_2} width="16" height="16" />
                            </button>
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

#[cfg(test)]
mod tests {
    use super::{progress_percent, reminder_identity};

    #[test]
    fn reminder_progress_is_bounded() {
        assert_eq!(progress_percent(5, 8), 62);
        assert_eq!(progress_percent(9, 8), 100);
        assert_eq!(progress_percent(0, 0), 0);
    }

    #[test]
    fn failed_inventory_discards_stale_recoverable_session() {
        use super::reminder_inventory;
        let next = reminder_inventory(&Err(
            PracticeSessionError::OutOfDate,
        ));
        assert!(next.stored.is_none());
        assert_eq!(next.invalid_records, 0);
        assert!(next.warning.is_some());
    }

    #[test]
    fn invalid_records_are_reported_without_discarding_them() {
        let snapshot = PracticeSessionInventory {
            sessions: Vec::new(),
            invalid_records: 2,
            invalid_ids: vec!["broken-one".into(), "broken-two".into()],
        };
        let next = reminder_inventory(&Ok(snapshot));
        assert!(next.stored.is_none());
        assert_eq!(next.invalid_records, 2);
        assert!(
            next.warning
                .as_ref()
                .is_some_and(|warning| warning.contains("2 saved"))
        );
    }

    #[test]
    fn dismissed_identity_tracks_the_session_not_reload_count() {
        let first = reminder_identity(Some("first"), false);
        assert_eq!(first, reminder_identity(Some("first"), true));
        assert_ne!(first, reminder_identity(Some("second"), false));
        assert_ne!(first, reminder_identity(None, true));
        assert_eq!(reminder_identity(None, false), None);
    }
}
