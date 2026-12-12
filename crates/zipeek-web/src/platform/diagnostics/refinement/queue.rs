use super::{BUTTON, FIELD, errors::DiagnosticIssue, field_change, history::JobList};
use crate::platform::service_hooks::use_refinement_service;
use std::rc::Rc;
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_db::refinement::{HistoryView, RefinementStatus};
use zipeek_ui::button::Button;
use zipeek_ui::input::NumberField;
use zipeek_ui::layout::FlowStyle;
use zipeek_ui::typography::Typography;

#[derive(Properties)]
pub struct Props {
    pub snapshot: Option<Rc<RefinementStatus>>,
    pub error: Option<String>,
    pub active: bool,
    pub on_error: Callback<DiagnosticIssue>,
}

impl PartialEq for Props {
    fn eq(&self, other: &Self) -> bool {
        self.error == other.error
            && self.active == other.active
            && self.on_error == other.on_error
            && match (&self.snapshot, &other.snapshot) {
                (Some(left), Some(right)) => Rc::ptr_eq(left, right),
                (None, None) => true,
                _ => false,
            }
    }
}

#[function_component(QueuePanel)]
pub fn queue_panel(props: &Props) -> Html {
    let service = use_refinement_service();
    let revision = use_state_eq(|| 0_u32);
    let action_message = use_state(|| None::<String>);
    let busy = use_state_eq(|| false);
    let entry_id = use_state_eq(String::new);
    let queue = props
        .snapshot
        .as_ref()
        .and_then(|value| value.queue.as_ref());
    let available = props.error.is_none() && queue.is_some_and(|value| value.available);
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
            let Ok(id) = entry_id.trim().parse::<u32>() else {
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
    let valid_entry = entry_id.trim().parse::<u32>().is_ok_and(|id| id > 0);
    html! {
        <div class="space-y-3">
            <section class="space-y-2 rounded-xl border border-line p-3">
                if let Some(queue) = queue {
                    if let Some(notice) = &queue.notice {
                        <p class={Typography::BodyMuted.class()}>{notice}</p>
                    }
                    if queue.initialized {
                        <div class="flex flex-wrap gap-2">
                            {for queue.states.iter().map(|item| html! {
                                <div class="rounded-lg bg-raised px-3 py-2">
                                    <p class={Typography::Caption.class()}>{item.state.replace('_', " ")}</p>
                                    <p class="font-semibold tabular-nums">{item.count}</p>
                                </div>
                            })}
                        </div>
                    }
                }
                <div class={FlowStyle::WrappingRow.class()}>
                    <NumberField min="1" class={FIELD} placeholder="Lexical entry ID" label="Lexical entry ID"
                        value={(*entry_id).clone()} on_input={field_change(entry_id.clone())} />
                    <Button class={BUTTON} on_click={enqueue} disabled={*busy || !available || !valid_entry} title="Prioritise entry" label="Prioritise entry">
                        <Icon data={IconData::LUCIDE_ARROW_UP} width="16" height="16" />{"Prioritise"}
                    </Button>
                    if let Some(message) = &*action_message { <span role="status" class="text-sm text-muted">{message}</span> }
                </div>
            </section>
            <JobList view={HistoryView::Queue} active={props.active} refresh_revision={*revision} on_error={props.on_error.clone()} />
        </div>
    }
}
