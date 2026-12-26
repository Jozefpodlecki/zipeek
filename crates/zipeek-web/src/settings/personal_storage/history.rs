use crate::platform::browser::use_browser_document;
use crate::platform::service_hooks::use_database_service;
use crate::platform::storage::*;
use crate::practice::use_practice_session_store;
use crate::shared::ui::ConfirmationDialog;
use crate::shared::ui::ConfirmationIntent;
use crate::word_sets::use_word_set_repository;
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_icons::IconData;
use zipeek_plugin_web::contexts::notifications::use_notification_bus;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::IconButton;
use zipeek_ui::typography::Typography;

use crate::platform::storage::personal_data::download_learning_database;
use crate::simulator::SimulatorTaskContext;
use crate::simulator::TaskPhase;
use crate::statistics::wipe_progress;
use zipeek_services::learning::LearningHistoryRepository;

const ACTION_CLASS: &str = "grid size-9 shrink-0 place-items-center rounded-lg border border-line text-ink hover:bg-raised focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent disabled:cursor-theme-disabled disabled:opacity-40";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Operation {
    Export,
    Wipe,
}

#[function_component(PersonalLearningHistoryPanel)]
pub fn personal_learning_history_panel() -> Html {
    let cap_document = use_browser_document();
    let cap_local_storage = use_local_storage();
    let cap_database_service = use_database_service();
    let cap_notifications = use_notification_bus();
    let cap_practice_sessions = use_practice_session_store();
    let storage_session = use_app_storage_session();
    let cap_word_sets = use_word_set_repository();
    let simulator = use_context::<SimulatorTaskContext>();
    let simulator_busy = simulator.is_some_and(|context| {
        matches!(
            context.state.phase,
            TaskPhase::Running | TaskPhase::Stopping
        )
    });
    let confirm_wipe = use_state(|| false);
    let busy = use_state_eq(|| None::<Operation>);
    let feedback = use_state(|| None::<Result<String, String>>);
    let in_flight = use_mut_ref(|| false);
    let mounted = use_mut_ref(|| true);
    {
        let mounted = mounted.clone();
        use_effect_with((), move |_| move || *mounted.borrow_mut() = false);
    }
    let run = {
        let busy = busy.clone();
        let feedback = feedback.clone();
        let in_flight = in_flight.clone();
        let mounted = mounted.clone();
        Callback::from(move |operation: Operation| {
            if *in_flight.borrow() || !*mounted.borrow() || simulator_busy {
                return;
            }
            *in_flight.borrow_mut() = true;
            busy.set(Some(operation));
            feedback.set(None);
            let document = cap_document.clone();
            let storage_session = storage_session.clone();
            let storage = cap_local_storage.clone();
            let sessions = cap_practice_sessions.clone();
            let notifications = cap_notifications.learning.clone();
            let database = cap_database_service.clone();
            let word_sets = cap_word_sets.clone();
            let busy = busy.clone();
            let feedback = feedback.clone();
            let in_flight = in_flight.clone();
            let mounted = mounted.clone();
            spawn_local(async move {
                let result = match operation {
                    Operation::Export => word_sets
                        .export_database()
                        .await
                        .and_then(|bytes| {
                            download_learning_database(&document, &bytes)
                                .map_err(|error| error.to_string())
                        })
                        .map(|()| "Learning database download requested.".to_owned()),
                    Operation::Wipe => {
                        let native = database.runtime().uses_native_database();
                        match storage_session {
                            Some(session) => wipe_progress(
                                &LearningHistoryRepository::new(database),
                                native,
                                &session,
                                &storage,
                                &sessions,
                                &notifications,
                            )
                            .await
                            .map_err(|error| error.to_string())
                            .map(|()| "Learning progress cleared. Personal collections and settings were kept.".to_owned()),
                            None => Err("This browser cannot check for other Zipeek windows".to_owned()),
                        }
                    }
                };
                *in_flight.borrow_mut() = false;
                if *mounted.borrow() {
                    busy.set(None);
                    feedback.set(Some(result));
                }
            });
        })
    };
    let on_export = run.reform(|_: MouseEvent| Operation::Export);
    let on_wipe = {
        let confirm_wipe = confirm_wipe.clone();
        Callback::from(move |_| confirm_wipe.set(true))
    };
    let on_cancel_wipe = {
        let confirm_wipe = confirm_wipe.clone();
        Callback::from(move |()| confirm_wipe.set(false))
    };
    let on_confirm_wipe = {
        let confirm_wipe = confirm_wipe.clone();
        Callback::from(move |()| {
            confirm_wipe.set(false);
            run.emit(Operation::Wipe);
        })
    };
    let disabled = busy.is_some() || simulator_busy;
    html! {
        <section
            data-personal-learning-history=""
            class="divide-y divide-line rounded-lg border border-line"
            aria-label="Learning database controls"
        >
            <div class="flex items-center justify-between gap-3 px-3 py-3">
                <div class="min-w-0 space-y-1">
                    <h3 class={Typography::SmallHeading.class()}>{"Export learning database"}</h3>
                    <p class={Typography::Caption.class()}>{"Download a checkpointed DuckDB file (up to 64 MiB). Browser-local course checkpoints are not included."}</p>
                </div>
                <IconButton
                    label="Export learning database"
                    title="Export learning database"
                    on_click={on_export}
                    disabled={disabled}
                    class={ACTION_CLASS}
                    data={DataAttributes::default().with("data-learning-database-export", "")}
                    icon={IconData::LUCIDE_DOWNLOAD}
                    width="18px"
                    height="18px"
                />
            </div>
            <div class="flex items-center justify-between gap-3 px-3 py-3">
                <div class="min-w-0 space-y-1">
                    <h3 class={Typography::SmallHeading.class()}>{"Wipe learning progress"}</h3>
                    <p class={Typography::Caption.class()}>{"Clear recorded activity and course progress, keeping your collections and settings."}</p>
                </div>
                <IconButton
                    label="Wipe learning progress"
                    title="Wipe learning progress"
                    on_click={on_wipe}
                    disabled={disabled}
                    class={ACTION_CLASS}
                    data={DataAttributes::default().with("data-personal-history-delete", "")}
                    icon={IconData::LUCIDE_TRASH_2}
                    width="18px"
                    height="18px"
                />
            </div>
            if *confirm_wipe { <ConfirmationDialog intent={ConfirmationIntent::Destructive} title="Wipe learning progress?" description="Permanently clear recorded activity and course progress. Word Sets, character collections, preferences and dictionary data are kept." confirm_label="Wipe progress" on_cancel={on_cancel_wipe} on_confirm={on_confirm_wipe} /> }
            if simulator_busy { <p role="status" class="p-3 text-xs text-muted">{"Stop the Learning Simulator before managing learning data."}</p> }
            if let Some(operation) = *busy {
                <p
                    role="status"
                    class="p-3 text-sm text-muted"
                >{match operation { Operation::Export => "Preparing database snapshot...", Operation::Wipe => "Clearing learning progress..." }}</p>
            }
            if let Some(result) = feedback.as_ref() {
                <p
                    role={if result.is_ok() { "status" } else { "alert" }}
                    data-learning-data-feedback=""
                    class="break-words p-3 text-sm text-ink"
                >
                    {match result { Ok(message) | Err(message) => message }}
                </p>
            }
        </section>
    }
}
