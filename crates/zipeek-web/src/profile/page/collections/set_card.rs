use zipeek_ui::button::IconButton;
use crate::courses::{MATERIAL_ACTION_CLASSES, MaterialPracticeAction, MaterialSetSummary};
use yew::prelude::*;
use yew_icons::IconData;
use zipeek_core::material::{MaterialSet, MaterialSetId};
use zipeek_db::learning::material_progress::MaterialProgress;

#[derive(Properties, PartialEq)]
pub struct AcquiredSetCardProps {
    pub set: MaterialSet,
    pub progress: Option<MaterialProgress>,
    pub selected: bool,
    pub on_select: Callback<MaterialSetId>,
}

#[function_component(AcquiredSetCard)]
pub fn acquired_set_card(props: &AcquiredSetCardProps) -> Html {
    let id = props.set.id.clone();
    let on_select = props.on_select.reform(move |_: MouseEvent| id.clone());
    let label = if props.selected { "Close collection" } else { "Browse collection" };
    let class = classes!("flex", "items-center", "gap-3", "rounded-xl", "border", "bg-surface", "p-3",
        if props.selected { "border-accent" } else { "border-line" });
    html! {
        <article {class} data-component="profile-material-set" data-material-set={props.set.id.to_string()}>
            <MaterialSetSummary set={props.set.clone()} progress={props.progress.clone()} />
            <div class="flex shrink-0 flex-col gap-1">
                <IconButton title={label} label={label} pressed={props.selected.to_string()} on_click={on_select} class={MATERIAL_ACTION_CLASSES} icon={if props.selected { IconData::LUCIDE_X } else { IconData::LUCIDE_EYE }} width="18px" height="18px" />
                <MaterialPracticeAction set={props.set.clone()} />
            </div>
        </article>
    }
}
