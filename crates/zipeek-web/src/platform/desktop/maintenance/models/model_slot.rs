use yew::prelude::*;
use yew_icons::IconData;
use zipeek_services::maintenance::{MaintenanceAction, ModelOverview, ModelSlot as Slot};
use zipeek_services::process::ServiceStatus;
use zipeek_ui::button::{ButtonVariant, IconButton};
use zipeek_ui::typography::Typography;

use super::{
    model_pack::ModelPack,
    resolved_model::{ResolvedModel, model_filename},
};

#[derive(Properties, PartialEq)]
pub struct ModelSlotProps {
    pub slot: Slot,
    pub models: Option<ModelOverview>,
    pub ai_status: Option<ServiceStatus>,
    pub act: Callback<MaintenanceAction>,
    pub busy: bool,
    pub pending: bool,
    pub embedded: bool,
    pub show_heading: bool,
}

#[function_component(ModelSlotView)]
pub fn model_slot_view(props: &ModelSlotProps) -> Html {
    let slot = props.slot;
    let on_choose = {
        let act = props.act.clone();
        Callback::from(move |_| act.emit(MaintenanceAction::ChooseExisting(slot)))
    };
    let container = if props.embedded {
        "space-y-3"
    } else {
        "space-y-3 border-t border-line pt-4"
    };
    html! {
        <div class={container} data-model-slot={format!("{:?}", slot).to_lowercase()}>
            if props.show_heading {
                <h3 class={Typography::SmallHeading.class()}>{slot.label()}</h3>
            }
            if let Some(models) = &props.models {
                if slot == Slot::Ai {
                    <ResolvedModel resolution={models.ai_resolution.clone()} status={props.ai_status.clone()} />
                } else if let Some(selection) = models.selections.get(&slot) {
                    if !models.packs.iter().any(|pack| pack.slot == slot && pack.selected) {
                        <p class="break-all text-sm" title={selection.clone()}>{model_filename(selection)}</p>
                    }
                }
                <div class="flex items-center justify-between gap-2">
                    <h4 class={Typography::SmallHeading.class()}>{"Available models"}</h4>
                    <IconButton variant={ButtonVariant::CompactIconOutline} on_click={on_choose.clone()} disabled={props.busy}
                        title="Browse local files" label="Browse local files"
                        icon={IconData::LUCIDE_FOLDER_OPEN} width="16px" height="16px" />
                </div>
                {for models.packs.iter().filter(|pack| pack.slot == slot).map(|pack| html! {
                    <ModelPack key={pack.id.clone()} pack={pack.clone()} act={props.act.clone()}
                        busy={props.busy} pending={props.pending} />
                })}
            } else {
                <p role="status" class={Typography::BodyMuted.class()}>{"Loading models…"}</p>
            }
        </div>
    }
}
