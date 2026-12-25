use super::MaterialPresentation;
use yew::prelude::*;
use yew_icons::Icon;
use zipeek_core::material::MaterialSet;
use zipeek_db::learning::material_progress::MaterialProgress;

#[derive(Properties, PartialEq)]
pub struct MaterialSetSummaryProps {
    pub set: MaterialSet,
    pub progress: Option<MaterialProgress>,
}

#[function_component(MaterialSetSummary)]
pub fn material_set_summary(props: &MaterialSetSummaryProps) -> Html {
    let presentation = MaterialPresentation::for_kind(props.set.kind);
    let progress = props.progress.as_ref().filter(|row| {
        row.set_id == props.set.id
            && row.total_items == props.set.member_count
            && row.learned_items <= row.total_items
    });
    let count = progress.map_or_else(
        || format!("{} {}", props.set.member_count, presentation.units),
        |row| {
            format!(
                "{} / {} {} learned",
                row.learned_items, row.total_items, presentation.units
            )
        },
    );
    html! {
        <>
            <div
                class="grid size-11 shrink-0 place-items-center rounded-lg bg-accent-soft text-accent"
                title={presentation.singular}
                aria-label={presentation.singular}
            >
                <Icon
                    data={presentation.icon}
                    width="24px"
                    height="24px"
                />
            </div>
            <div class="min-w-0 flex-1 space-y-1">
                <h3 class="text-sm font-semibold leading-snug wrap-break-word">{&props.set.title}</h3>
                <p
                    class="text-xs text-muted tabular-nums"
                    data-material-learned={progress.map(|row| row.learned_items.to_string())}
                    data-material-total={props.set.member_count.to_string()}
                >{count}</p>
            </div>
        </>
    }
}
