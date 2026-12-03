use crate::shared::ui::confirmation_dialog::ConfirmationDialog;
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_icons::{Icon, IconData};

use crate::simulator::task::SimulatorTaskContext;
use crate::simulator::task::TaskPhase;
use crate::app::hooks::use_app_environment;
use crate::statistics::learning_history;
use crate::platform::storage::personal_data::download_learning_database;

const ACTION_CLASS: &str = "grid size-9 shrink-0 place-items-center rounded-lg border border-line text-ink hover:bg-raised focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent disabled:cursor-not-allowed disabled:opacity-40";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Operation {
    Export,
    Wipe,
}

#[function_component(PersonalLearningHistoryPanel)]
pub(super) fn personal_learning_history_panel() -> Html {
    let environment = use_app_environment();
    let simulator = use_context::<SimulatorTaskContext>();
    let simulator_busy = simulator.is_some_and(|context| matches!(context.state.phase, TaskPhase::Running | TaskPhase::Stopping));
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
            if *in_flight.borrow() || !*mounted.borrow() || simulator_busy { return; }
            *in_flight.borrow_mut() = true;
            busy.set(Some(operation));
            feedback.set(None);
            let environment = environment.clone();
            let busy = busy.clone();
            let feedback = feedback.clone();
            let in_flight = in_flight.clone();
            let mounted = mounted.clone();
            spawn_local(async move {
                let result = match operation {
                    Operation::Export => {
                        learning_history::export_database(&environment).await
                            .and_then(|bytes| download_learning_database(&environment.document, &bytes).map_err(|error| error.to_string()))
                            .map(|()| "Learning database download requested.".to_owned())
                    }
                    Operation::Wipe => learning_history::wipe_progress(&environment).await
                        .map(|()| "Learning progress cleared. Personal collections and settings were kept.".to_owned()),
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
    let on_wipe = { let confirm_wipe = confirm_wipe.clone(); Callback::from(move |_| confirm_wipe.set(true)) };
    let on_cancel_wipe = { let confirm_wipe = confirm_wipe.clone(); Callback::from(move |()| confirm_wipe.set(false)) };
    let on_confirm_wipe = { let confirm_wipe = confirm_wipe.clone(); Callback::from(move |()| { confirm_wipe.set(false); run.emit(Operation::Wipe); }) };
    let disabled = busy.is_some() || simulator_busy;
    html! {
        <section data-personal-learning-history="" class="divide-y divide-line rounded-lg border border-line" aria-label="Learning database controls">
            <div class="flex items-center justify-between gap-3 px-3 py-3">
                <div class="min-w-0 space-y-1">
                    <h3 class="text-sm font-semibold">{"Export learning database"}</h3>
                    <p class="text-xs text-muted">{"Download a checkpointed DuckDB file (up to 64 MiB). Browser-local course checkpoints are not included."}</p>
                </div>
                <button type="button" data-learning-database-export="" aria-label="Export learning database" title="Export learning database"
                    onclick={on_export} {disabled} class={ACTION_CLASS}>
                    <Icon data={IconData::LUCIDE_DOWNLOAD} width="18px" height="18px" />
                </button>
            </div>
            <div class="flex items-center justify-between gap-3 px-3 py-3">
                <div class="min-w-0 space-y-1">
                    <h3 class="text-sm font-semibold">{"Wipe learning progress"}</h3>
                    <p class="text-xs text-muted">{"Clear recorded activity and course progress, keeping your collections and settings."}</p>
                </div>
                <button type="button" data-personal-history-delete="" aria-label="Wipe learning progress" title="Wipe learning progress"
                    onclick={on_wipe} {disabled} class={ACTION_CLASS}>
                    <Icon data={IconData::LUCIDE_TRASH_2} width="18px" height="18px" />
                </button>
            </div>
            if *confirm_wipe { <ConfirmationDialog title="Wipe learning progress?" description="Permanently clear recorded activity and course progress. Word Sets, character collections, preferences and dictionary data are kept." confirm_label="Wipe progress" on_cancel={on_cancel_wipe} on_confirm={on_confirm_wipe} /> }
            if simulator_busy { <p role="status" class="p-3 text-xs text-muted">{"Stop the Learning Simulator before managing learning data."}</p> }
            if let Some(operation) = *busy {
                <p role="status" class="p-3 text-sm text-muted">{match operation { Operation::Export => "Preparing database snapshot...", Operation::Wipe => "Clearing learning progress..." }}</p>
            }
            if let Some(result) = feedback.as_ref() {
                <p role={if result.is_ok() { "status" } else { "alert" }} data-learning-data-feedback="" class="break-words p-3 text-sm text-ink">
                    {match result { Ok(message) | Err(message) => message }}
                </p>
            }
        </section>
    }
}
