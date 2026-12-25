use yew::prelude::*;
use yew_icons::IconData;
use zipeek_services::maintenance::{MaintenanceAction, ModelOverview, ModelSlot as Slot};
use zipeek_services::process::ServiceStatus;
use zipeek_ui::button::*;
use zipeek_ui::typography::Typography;

use super::{model_pack::ModelPack, resolved_model::*};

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
        <div
            class={container}
            data-model-slot={format!("{:?}", slot).to_lowercase()}
        >
            if props.show_heading {
                <h3 class={Typography::SmallHeading.class()}>{slot.label()}</h3>
            }
            if let Some(models) = &props.models {
                if slot == Slot::Ai {
                    <ResolvedModel
                        resolution={models.ai_resolution.clone()}
                        status={props.ai_status.clone()}
                    />
                } else if let Some(selection) = models.selections.get(&slot) {
                    if !models.packs.iter().any(|pack| pack.slot == slot && pack.selected) {
                        <p
                            class="break-all text-sm"
                            title={selection.clone()}
                        >{model_filename(selection)}</p>
                    }
                }
                if models.local_speech.iter().any(|model| model.slot == slot) {
                    <h4 class={Typography::SmallHeading.class()}>{"Detected local models"}</h4>
                    {for models.local_speech.iter().filter(|model| model.slot == slot).map(|model| {
                        let act = props.act.clone();
                        let id = model.id.clone();
                        let select = Callback::from(move |_| act.emit(MaintenanceAction::SelectModel(id.clone())));
                        html! {
                            <article
                                class="space-y-2 rounded-lg border border-line p-3"
                                data-local-model={model.id.clone()}
                            >
                                <div class="flex items-center gap-2">
                                    <div class="min-w-0 flex-1">
                                        <p class="text-sm font-medium">{&model.name}</p>
                                        <p class={Typography::Caption.class()}>{if model.error.is_some() { "Invalid local files" } else if model.selected { "Configured for next service start" } else { "Detected locally" }}</p>
                                        <p class="break-all text-xs text-muted">{&model.path}</p>
                                    </div>
                                    <IconButton
                                        variant={ButtonVariant::CompactIconOutline}
                                        on_click={select}
                                        disabled={props.busy || model.selected || model.error.is_some()}
                                        title="Select for next service start"
                                        label="Select local model"
                                        icon={IconData::LUCIDE_CHECK}
                                    />
                                </div>
                                if let Some(error) = &model.error {
                                    <p
                                        role="alert"
                                        class="text-sm"
                                    >{error}</p>
                                }
                            </article>
                        }
                    })}
                }
                <div class="flex items-center justify-between gap-2">
                    <h4 class={Typography::SmallHeading.class()}>{"Available models"}</h4>
                    <IconButton
                        variant={ButtonVariant::CompactIconOutline}
                        on_click={on_choose.clone()}
                        disabled={props.busy}
                        title="Browse local files"
                        label="Browse local files"
                        icon={IconData::LUCIDE_FOLDER_OPEN}
                        width="16px"
                        height="16px"
                    />
                </div>
                {for models.packs.iter().filter(|pack| pack.slot == slot).map(|pack| html! {
                    <ModelPack
                        key={pack.id.clone()}
                        pack={pack.clone()}
                        act={props.act.clone()}
                        busy={props.busy}
                        pending={props.pending}
                    />
                })}
            } else {
                <p
                    role="status"
                    class={Typography::BodyMuted.class()}
                >{"Loading models…"}</p>
            }
        </div>
    }
}
