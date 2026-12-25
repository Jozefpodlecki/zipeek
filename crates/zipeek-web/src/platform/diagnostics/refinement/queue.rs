use super::{BUTTON, errors::DiagnosticIssue, history::JobList};
use crate::platform::service_hooks::use_refinement_service;
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_db::refinement::HistoryView;
use zipeek_ui::button::Button;
use zipeek_ui::input::*;
use zipeek_ui::layout::FlowStyle;

#[derive(Properties, PartialEq)]
pub struct Props {
    pub available: bool,
    pub active: bool,
    pub live: bool,
    pub on_error: Callback<DiagnosticIssue>,
}

#[function_component(QueuePanel)]
pub fn queue_panel(props: &Props) -> Html {
    let service = use_refinement_service();
    let revision = use_state_eq(|| 0_u32);
    let action_message = use_state(|| None::<String>);
    let busy = use_state_eq(|| false);
    let entry_id = use_state_eq(|| None::<u32>);
    let available = props.available;
    let enqueue = {
        let service = service.clone();
        let entry_id = entry_id.clone();
        let message = action_message.clone();
        let on_error = props.on_error.clone();
        let revision = revision.clone();
        let busy = busy.clone();
        Callback::from(move |_: MouseEvent| {
            if *busy {
                return;
            }
            let Some(id) = *entry_id else {
                on_error.emit(DiagnosticIssue::new(
                    "REFINEMENT_ENQUEUE",
                    "Invalid entry ID",
                    "Enter a positive lexical entry ID".into(),
                ));
                return;
            };
            if id == 0 {
                on_error.emit(DiagnosticIssue::new(
                    "REFINEMENT_ENQUEUE",
                    "Invalid entry ID",
                    "Enter a positive lexical entry ID".into(),
                ));
                return;
            }
            let service = service.clone();
            let busy = busy.clone();
            let message = message.clone();
            let on_error = on_error.clone();
            let revision = revision.clone();
            busy.set(true);
            message.set(None);
            spawn_local(async move {
                match service.enqueue(id).await {
                    Ok(result) => {
                        message.set(Some(format!("Prioritised {}", result.target)));
                        revision.set(revision.wrapping_add(1));
                    }
                    Err(error) => on_error.emit(DiagnosticIssue::new(
                        "REFINEMENT_ENQUEUE",
                        "Could not prioritise entry",
                        error.to_string(),
                    )),
                }
                busy.set(false);
            });
        })
    };
    let valid_entry = entry_id.is_some_and(|id| id > 0);
    let on_entry = {
        let entry_id = entry_id.clone();
        Callback::from(move |value: Option<u64>| entry_id.set(value.and_then(|value| u32::try_from(value).ok())))
    };
    html! {
        <div class="space-y-3">
            <section class="min-w-0">
                <div class={FlowStyle::WrappingRow.class()}>
                    <NumberField
                        range={IntegerRange::new(1, u64::from(u32::MAX), 1)}
                        class="w-full sm:w-auto"
                        placeholder="Lexical entry ID"
                        label="Lexical entry ID"
                        value={(*entry_id).map(u64::from)}
                        update={NumberUpdate::Live(on_entry)}
                    />
                    <Button
                        class={BUTTON}
                        on_click={enqueue}
                        disabled={*busy || !available || !valid_entry}
                        title="Prioritise entry"
                        label="Prioritise entry"
                    >
                        <Icon
                            data={IconData::LUCIDE_ARROW_UP}
                            width="16"
                            height="16"
                        />{"Prioritise"}
                    </Button>
                    if let Some(message) = &*action_message { <span role="status" class="text-sm text-muted">{message}</span> }
                </div>
            </section>
            <JobList
                view={HistoryView::Queue}
                active={props.active}
                live={props.live}
                refresh_revision={*revision}
                on_error={props.on_error.clone()}
            />
        </div>
    }
}
