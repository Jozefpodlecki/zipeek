use zipeek_ui::layout::FlowStyle;
use zipeek_ui::typography::Typography;
use zipeek_ui::input::NumberField;
use zipeek_ui::button::Button;
use super::{BUTTON, FIELD, field_change};
use crate::platform::service_hooks::use_refinement_service;
use std::rc::Rc;
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_db::refinement::RefinementStatus;

#[derive(Properties)]
pub struct Props {
    pub snapshot: Option<Rc<RefinementStatus>>,
    pub error: Option<String>,
}

impl PartialEq for Props {
    fn eq(&self, other: &Self) -> bool {
        self.error == other.error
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
    let action_error = use_state(|| None::<String>);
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
        let error = action_error.clone();
        let busy = busy.clone();
        Callback::from(move |_: MouseEvent| {
            if *busy {
                return;
            }
            let Ok(id) = entry_id.trim().parse::<u32>() else {
                error.set(Some("Enter a positive lexical entry ID".into()));
                return;
            };
            if id == 0 {
                error.set(Some("Enter a positive lexical entry ID".into()));
                return;
            }
            let service = service.clone();
            let busy = busy.clone();
            let message = message.clone();
            let error = error.clone();
            busy.set(true);
            error.set(None);
            message.set(None);
            spawn_local(async move {
                match service.enqueue(id).await {
                    Ok(result) => message.set(Some(format!("Prioritised {}", result.target))),
                    Err(value) => error.set(Some(value.to_string())),
                }
                busy.set(false);
            });
        })
    };
    html! {
        <div class="space-y-3">
            if let Some(error) = &*action_error { <p role="alert" class="text-sm text-danger">{error}</p> }
            if let Some(message) = &*action_message { <p role="status" class="text-sm">{message}</p> }
                    if let Some(queue) = queue {
                        <section class="space-y-2 rounded-xl border border-line p-3">
                            <h4 class="flex items-center gap-2 font-medium">
                                <Icon data={IconData::LUCIDE_LIST} width="18" height="18" class="text-muted" />
                                {"Persistent queue"}
                            </h4>
                            if props.error.is_some() {
                                <p class={Typography::Caption.class()}>{"Last known queue snapshot"}</p>
                            }
                            if !queue.initialized {
                                <p class={Typography::BodyMuted.class()}>{"Queue will be prepared when the worker starts or an entry is prioritised."}</p>
                            } else {
                                <div class="flex flex-wrap gap-3">
                                    {for queue.states.iter().map(|item| html! {
                                        <div class="rounded-lg bg-raised px-3 py-2">
                                            <p class={Typography::Caption.class()}>{item.state.replace('_', " ")}</p>
                                            <p class="font-semibold tabular-nums">{item.count}</p>
                                        </div>
                                    })}
                                </div>
                            }
                            if let Some(totals) = &queue.totals {
                                <p class={Typography::BodyMuted.class()}>
                                    {format!("{} entries · {} raw records · {} eligible jobs · {} entries changed", totals.lexical_entries, totals.raw_records, totals.eligible_jobs, totals.refined_entries)}
                                </p>
                            }
                        </section>
                    } else {
                        <p class={Typography::BodyMuted.class()}>{"Waiting for dictionary queue status"}</p>
                    }
                    <section class="space-y-2 rounded-xl border border-line p-3">
                        <h4 class="flex items-center gap-2 font-medium">
                            <Icon data={IconData::LUCIDE_ARROW_UP} width="18" height="18" class="text-muted" />
                            {"Prioritise entry"}
                        </h4>
                        <div class={FlowStyle::WrappingRow.class()}>
                            <NumberField
                                min="1"
                                class={FIELD}
                                placeholder="Lexical entry ID"
                                label="Lexical entry ID"
                                value={(*entry_id).clone()}
                                on_input={field_change(entry_id.clone())}
                            />
                            <Button class={BUTTON} on_click={enqueue} disabled={*busy || !available} title="Prioritise entry" label="Prioritise entry">
                                <Icon data={IconData::LUCIDE_ARROW_UP} width="16" height="16" />
                                {"Enqueue"}
                            </Button>
                        </div>
                        <p class={Typography::Caption.class()}>{"Moves an eligible entry ahead of the normal queue. Authored entries are protected."}</p>
                    </section>
        </div>
    }
}
