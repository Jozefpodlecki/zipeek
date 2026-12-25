use zipeek_ui::typography::Typography;
mod model_pack;
mod model_slot;
mod resolved_model;

use yew::prelude::*;
use zipeek_services::maintenance::{MaintenanceAction, ModelSlot};
use zipeek_ui::button::*;
use zipeek_ui::feedback::*;

use crate::platform::service_hooks::use_is_desktop;
use zipeek_services::process::ServiceStatus;

use super::use_maintenance;
use model_slot::ModelSlotView;
use resolved_model::ResolvedModel;

#[derive(Properties, PartialEq)]
pub struct ModelDownloadsProps {
    pub slots: Vec<ModelSlot>,
    #[prop_or_default]
    pub embedded: bool,
    #[prop_or_default]
    pub ai_status: Option<ServiceStatus>,
}

#[function_component(ModelDownloads)]
pub fn model_downloads(props: &ModelDownloadsProps) -> Html {
    let is_desktop = use_is_desktop();
    let maintenance = use_maintenance();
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
    let apply = {
        let act = maintenance.act.clone();
        Callback::from(move |_| act.emit(MaintenanceAction::ApplySpeechModels))
    };
    html! {
        <section
            class={container}
            data-model-downloads=""
            aria-label="Local model downloads"
        >
            if !props.embedded {
                <h2 class={Typography::SectionTitle.class()}>{"Local models"}</h2>
            }
            {for props.slots.iter().copied().map(|slot| html! {
                <ModelSlotView
                    {slot}
                    models={state.models.clone()}
                    ai_status={props.ai_status.clone()}
                    act={maintenance.act.clone()}
                    {busy}
                    {pending}
                    embedded={props.embedded}
                    show_heading={!props.embedded || props.slots.len() > 1}
                />
            })}
            if props.slots.iter().any(|slot| matches!(slot, ModelSlot::Tts | ModelSlot::Stt)) {
                <Button
                    on_click={apply}
                    disabled={busy}
                >{"Apply & restart speech service"}</Button>
                <p class={Typography::BodyMuted.class()}> {"Applies saved speech checkpoints. Active speech may be interrupted."} </p>
            }
            if let Some(error) = state.poll_error.as_ref().or(state.action_error.as_ref()) {
                <StatusNotice
                    kind={StatusKind::Error}
                    message={error.clone()}
                />
            }
            if pending {
                <p
                    role="status"
                    class={Typography::BodyMuted.class()}
                >{if state.pending == Some(MaintenanceAction::ApplySpeechModels) { "Applying speech models and waiting for service readiness…" } else { "Checking your selection..." }}</p>
            }
        </section>
    }
}

#[derive(Properties, PartialEq)]
pub struct SelectedAiModelProps {
    pub status: Option<ServiceStatus>,
}

#[function_component(SelectedAiModel)]
pub fn selected_ai_model(props: &SelectedAiModelProps) -> Html {
    let maintenance = use_maintenance();
    let state = &maintenance.state;
    html! {
        <>
            if let Some(models) = &state.models {
                <ResolvedModel
                    resolution={models.ai_resolution.clone()}
                    status={props.status.clone()}
                />
            } else if state.poll_error.is_none() {
                <p
                    role="status"
                    class={Typography::BodyMuted.class()}
                >{"Loading model…"}</p>
            }
            if let Some(error) = &state.poll_error {
                <StatusNotice
                    kind={StatusKind::Error}
                    message={error.clone()}
                />
            }
        </>
    }
}
