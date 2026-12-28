use crate::shared::ui::ConfirmationIntent;
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use yew_router::prelude::*;
use zipeek_services::{AppServices, window::ApplicationWindowStatus};
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::IconButton;
use zipeek_ui::layout::ActionToolbar;
use zipeek_ui::typography::Typography;

use crate::app::Route;
use crate::practice::session_ui::session_overview::SessionOverview;
use crate::shared::ui::*;
use zipeek_application::practice::session::PracticeSession;

#[derive(Properties, PartialEq)]
pub struct PracticeSessionRecoveryProps {
    pub session: Option<PracticeSession>,
    pub warning: Option<String>,
    #[prop_or_default]
    pub has_invalid_records: bool,
    pub on_retry: Callback<MouseEvent>,
    pub on_discard_session: Callback<()>,
    pub on_clear_invalid_records: Callback<MouseEvent>,
}

#[function_component(PracticeSessionRecovery)]
pub fn practice_session_recovery(props: &PracticeSessionRecoveryProps) -> Html {
    let services = use_context::<AppServices>().expect("Application services provider is required");
    let status = use_context::<ApplicationWindowStatus>().unwrap_or_default();
    let running = props
        .session
        .as_ref()
        .is_some_and(|session| status.session_id.as_deref() == Some(session.id.as_str()));
    let error = use_state_eq(|| None::<String>);
    let focus = {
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
    let pending_discard = use_state_eq(|| false);
    let ask_discard = {
        let pending_discard = pending_discard.clone();
        Callback::from(move |_: MouseEvent| pending_discard.set(true))
    };
    let cancel = {
        let pending_discard = pending_discard.clone();
        Callback::from(move |(): ()| pending_discard.set(false))
    };
    let confirm = {
        let pending_discard = pending_discard.clone();
        let discard = props.on_discard_session.clone();
        Callback::from(move |(): ()| {
            if *pending_discard {
                pending_discard.set(false);
                discard.emit(());
            }
        })
    };
    html! {
        <section
            data-component="practice-setup-page"
            data-state="recovery"
            data-practice-session-blocked=""
            class="flex w-full min-w-0 flex-col gap-4 md:h-full md:min-h-0 md:overflow-y-auto"
        >
            <header class="flex flex-wrap items-center justify-between gap-3 rounded-xl border border-line bg-surface/95 p-3">
                <h1 class={Typography::SectionTitle.class()}>{if props.has_invalid_records && props.session.is_none() { "Practice session expired" } else if props.session.as_ref().is_some_and(PracticeSession::is_completed) { "Recover practice results" } else { "Continue practice" }}</h1>

                    <ActionToolbar>
                        {if running { html! {
                            <IconButton label="Switch to session" title="Switch to session" on_click={focus} icon={IconData::LUCIDE_PLAY} />
                        } } else if let Some(session) = &props.session {
                            html! {
                                <Link<Route>
                                    to={Route::LocalPracticeSession { id: session.id.to_string() }}
                                    classes="inline-flex size-11 items-center justify-center rounded-xl bg-brand-action text-white transition hover:brightness-110 focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-brand-action"
                                >
                                    <span
                                        title={if session.is_completed() { "Recover results" } else { "Resume practice" }}
                                        class="grid size-full place-items-center"
                                    >
                                        <Icon
                                            data={IconData::LUCIDE_PLAY}
                                            width="22"
                                            height="22"
                                        />
                                        <span class="sr-only">{if session.is_completed() { "Recover results" } else { "Resume practice" }}</span>
                                    </span>
                                </Link<Route>>
                            }
                        } else {
                            Html::default()
                        }}
                        {if props.session.is_some() { html! {
                            <IconButton
                                label="Delete saved session"
                                title="Delete saved session"
                                on_click={ask_discard}
                                class="inline-flex size-11 items-center justify-center rounded-xl border border-line text-muted transition hover:bg-raised hover:text-ink disabled:opacity-50 focus-visible:outline focus-visible:outline-2 focus-visible:outline-accent"
                                disabled={props.session.is_none() || running}
                                data={DataAttributes::default().with("data-action", "discard-practice-session")}
                                icon={IconData::LUCIDE_TRASH_2}
                                width="18"
                                height="18"
                            />
                        } } else { Html::default() }}
                        {if props.has_invalid_records {
                            html! {
                                <IconButton
                                    label="Discard invalid saved sessions"
                                    title="Discard invalid saved sessions"
                                    on_click={props.on_clear_invalid_records.clone()}
                                    class="inline-flex size-11 items-center justify-center rounded-lg border border-line transition hover:bg-raised focus-visible:outline focus-visible:outline-2 focus-visible:outline-accent"
                                    data={DataAttributes::default().with("data-action", "clear-invalid-practice-sessions")}
                                    icon={IconData::LUCIDE_TRASH_2}
                                    width="16"
                                    height="16"
                                />
                            }
                        } else {
                            Html::default()
                        }}
                        {if !props.has_invalid_records && (props.session.is_none() || props.warning.is_some()) { html! {
                            <IconButton
                                label="Retry saved session check"
                                title="Retry saved session check"
                                on_click={props.on_retry.clone()}
                                class="inline-flex size-11 items-center justify-center rounded-xl border border-line transition hover:bg-raised focus-visible:outline focus-visible:outline-2 focus-visible:outline-accent"
                                data={DataAttributes::default().with("data-action", "retry-practice-session-inventory")}
                                icon={IconData::LUCIDE_REFRESH_CW}
                                width="18"
                                height="18"
                            />
                        } } else { Html::default() }}
                    </ActionToolbar>
            </header>
            if let Some(message) = &*error { <p role="alert" class="text-danger">{message}</p> }
            if let Some(warning) = &props.warning {
                <p
                    role="status"
                    class="rounded-xl border border-line bg-surface p-3 text-sm text-ink"
                >{warning}</p>
            }
            if let Some(session) = &props.session {
                <SessionOverview session={session.clone()} />
            }
            if *pending_discard {
                <ConfirmationDialog
                    intent={ConfirmationIntent::Destructive}
                    title="Discard practice?"
                    description="This saved session and its recorded progress will be removed."
                    confirm_label="Discard saved session"
                    action_presentation={ConfirmationActionPresentation::Icons}
                    on_cancel={cancel}
                    on_confirm={confirm}
                />
            }
        </section>
    }
}
