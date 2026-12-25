use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_core::material::*;
use zipeek_db::learning::material_progress::MaterialProgress;

use super::ACTION_CLASSES;
use crate::courses::state::SetAcquisition;
use crate::courses::*;
use zipeek_plugin_web::presentation::InlineError;
use zipeek_ui::button::BusyButton;

#[derive(Properties, PartialEq)]
pub struct SetPanelProps {
    pub set: MaterialSet,
    pub acquisition: SetAcquisition,
    pub progress: Option<MaterialProgress>,
    pub on_acquire: Callback<MaterialSetId>,
}

#[function_component(SetPanel)]
pub fn set_panel(props: &SetPanelProps) -> Html {
    let acquire = {
        let id = props.set.id.clone();
        let callback = props.on_acquire.clone();
        Callback::from(move |_: MouseEvent| callback.emit(id.clone()))
    };
    let (action_icon, action_label) = match &props.acquisition {
        SetAcquisition::Acquired => (IconData::LUCIDE_CHECK, "Acquired"),
        SetAcquisition::Pending => (IconData::LUCIDE_REFRESH_CW, "Acquiring"),
        SetAcquisition::Failed(_) => (IconData::LUCIDE_REFRESH_CW, "Retry acquisition"),
        SetAcquisition::Available => (IconData::LUCIDE_PLUS, "Acquire set"),
        SetAcquisition::Unavailable => (IconData::LUCIDE_PLUS, "Acquisition unavailable"),
    };
    let pending = matches!(&props.acquisition, SetAcquisition::Pending);
    let acquired = matches!(&props.acquisition, SetAcquisition::Acquired);
    html! {
        <article
            data-component="world-material-set"
            data-material-set={props.set.id.to_string()}
            class="rounded-lg border border-line bg-surface p-3 space-y-2"
        >
            <div class="flex items-start gap-3">
                <MaterialSetSummary
                    set={props.set.clone()}
                    progress={props.progress.clone()}
                />
                <div class="flex shrink-0 flex-col gap-1">
                    <BusyButton
                        pending={pending}
                        title={action_label}
                        label={action_label}
                        disabled={!props.acquisition.actionable()}
                        on_click={acquire}
                        class={ACTION_CLASSES}
                    >
                        <Icon
                            data={action_icon}
                            width="18px"
                            height="18px"
                        />
                    </BusyButton>
                    if acquired {
                        <MaterialPracticeAction set={props.set.clone()} />
                    }
                </div>
            </div>
            if let SetAcquisition::Failed(error) = &props.acquisition {
                <InlineError
                    message="Acquisition failed"
                    code="courses-acquisition"
                    details={error.to_string()}
                />
            }
        </article>
    }
}
