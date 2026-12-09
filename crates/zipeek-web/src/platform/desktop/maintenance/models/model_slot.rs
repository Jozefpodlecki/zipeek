use zipeek_ui::typography::Typography;
use zipeek_ui::button::Button;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_services::maintenance::{MaintenanceAction, ModelOverview, ModelSlot as Slot};
use zipeek_services::process::ServiceStatus;

use super::super::BUTTON;
use super::{model_pack::ModelPack, resolved_model::ResolvedModel};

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
                    <p class="text-sm font-medium">{"Managed downloads (optional)"}</p>
                } else {
                    <p class="break-all text-sm text-muted">
                        {format!("Selected: {}", models.selections.get(&slot).map(String::as_str).unwrap_or("Current service default"))}
                    </p>
                }
                {for models.packs.iter().filter(|pack| pack.slot == slot).map(|pack| html! {
                    <ModelPack key={pack.id.clone()} pack={pack.clone()} act={props.act.clone()}
                        busy={props.busy} pending={props.pending} />
                })}
            } else {
                <p role="status" class={Typography::BodyMuted.class()}>{"Loading model information..."}</p>
            }
            <Button class={BUTTON} on_click={on_choose} disabled={props.busy} title="Browse local files" label="Browse local files">
                <Icon data={IconData::LUCIDE_FOLDER} width="16px" height="16px" />
                {"Browse local files"}
            </Button>
        </div>
    }
}
