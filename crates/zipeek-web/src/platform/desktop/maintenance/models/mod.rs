use zipeek_ui::typography::Typography;
mod model_pack;
mod model_slot;
mod resolved_model;

use yew::prelude::*;
use zipeek_services::maintenance::ModelSlot;
use zipeek_ui::feedback::{StatusKind, StatusNotice};

use crate::platform::service_hooks::{use_ai_service, use_is_desktop};

use super::use_maintenance;
use model_slot::ModelSlotView;

#[derive(Properties, PartialEq)]
pub struct ModelDownloadsProps {
    pub slots: Vec<ModelSlot>,
    #[prop_or_default]
    pub embedded: bool,
}

#[function_component(ModelDownloads)]
pub fn model_downloads(props: &ModelDownloadsProps) -> Html {
    let is_desktop = use_is_desktop();
    let maintenance = use_maintenance();
    let service = use_ai_service(is_desktop && props.slots.contains(&ModelSlot::Ai));
    if !is_desktop {
        return Html::default();
    }
    let state = &maintenance.state;
    let container = if props.embedded {
        "space-y-3 min-w-0"
    } else {
        "space-y-3 min-w-0 rounded-2xl border border-line bg-surface p-5 sm:p-6"
    };
    let pending = state.pending.is_some();
    let busy = pending
        || state
            .models
            .as_ref()
            .is_some_and(|models| models.packs.iter().any(|pack| pack.status.phase.busy()))
        || state
            .update
            .as_ref()
            .is_some_and(|update| update.phase.busy());
    html! {
        <section class={container} data-model-downloads="" aria-label="Local model downloads">
            if !props.embedded {
                <h2 class={Typography::SectionTitle.class()}>{"Local models"}</h2>
            }
            <p class={Typography::Caption.class()}>{"Model selection applies on the next service start."}</p>
            {for props.slots.iter().copied().map(|slot| html! {
                <ModelSlotView {slot} models={state.models.clone()} ai_status={service.status.clone()}
                    act={maintenance.act.clone()} {busy} {pending} embedded={props.embedded}
                    show_heading={!props.embedded || props.slots.len() > 1} />
            })}
            if let Some(error) = state.poll_error.as_ref().or(state.action_error.as_ref()) {
                <StatusNotice kind={StatusKind::Error} message={error.clone()} />
            }
            if pending {
                <p role="status" class={Typography::BodyMuted.class()}>{"Checking your selection..."}</p>
            }
        </section>
    }
}
