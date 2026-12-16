use super::{CARD, CONTROL};
use web_sys::HtmlInputElement;
use yew::prelude::*;
use zipeek_application::statistics::{ItemRow, RecognitionRow};
use zipeek_ui::display::DataTable;
use zipeek_ui::input::SearchField;
use zipeek_ui::layout::SectionHeader;
use zipeek_ui::typography::Typography;

#[derive(Properties, PartialEq)]
pub struct EvidenceTableProps {
    pub items: Vec<ItemRow>,
    #[prop_or_default]
    pub review: bool,
}

#[function_component(EvidenceTable)]
pub fn evidence_table(props: &EvidenceTableProps) -> Html {
    let search = use_state(String::new);
    let on_search = {
        let search = search.clone();
        Callback::from(move |event: InputEvent| {
            if let Some(input) = event.target_dyn_into::<HtmlInputElement>() {
                search.set(input.value());
            }
        })
    };
    let needle = search.trim().to_lowercase();
    let rows = props
        .items
        .iter()
        .filter(|row| {
            (!props.review || row.mistakes > 0 || row.observations < 10)
                && (row.label.to_lowercase().contains(&needle) || row.item_id.contains(&needle))
        })
        .collect::<Vec<_>>();
    html! { <section class={CARD}>
        <SectionHeader title={if props.review { "Mistakes and practice gaps" } else { "Practice observations" }} description="Item evidence in the selected period. Counts do not imply proficiency."><SearchField label="Filter items on this page" placeholder="Filter this page" class={CONTROL} value={(*search).clone()} on_input={on_search} /></SectionHeader>
        <div class="mt-4 overflow-x-auto"><DataTable class="w-full min-w-[32rem] text-left text-sm"><caption class="sr-only">{"Recorded item observations"}</caption><thead class="text-xs text-muted"><tr><th scope="col" class="pb-3">{"Item"}</th><th scope="col" class="pb-3 text-right">{"Observations"}</th><th scope="col" class="pb-3 text-right">{"Correct"}</th><th scope="col" class="pb-3 text-right">{"Mistakes"}</th><th scope="col" class="pb-3 text-right">{"Assisted"}</th></tr></thead><tbody>
            {for rows.iter().map(|row| html! {
                <tr
                    key={format!("{}:{}", row.domain, row.item_id)}
                    data-stats-assessed-target={row.label.clone()}
                    class="border-t border-line"
                >
                    <th
                        scope="row"
                        class="py-3 pr-4 font-medium"
                    >
                        <span>
                            {&row.label}
                        </span>
                        <span class="mt-1 block text-xs font-normal text-muted">
                            {format!("{} ? {}", row.domain, row.item_id)}
                        </span>
                    </th>
                    <td class="text-right tabular-nums">
                        {row.observations}
                    </td>
                    <td class="text-right tabular-nums">
                        {row.correct}
                    </td>
                    <td class="text-right tabular-nums">
                        {row.mistakes}
                    </td>
                    <td class="text-right tabular-nums">
                        {row.assisted}
                    </td>
                </tr>
            })}
        </tbody></DataTable></div>
        if rows.is_empty() { <p class="py-8 text-center text-sm text-muted">{if props.items.is_empty() { "No item observations recorded in this period." } else { "No matching items on this page." }}</p> }
        if props.review { <p class="mt-3 text-xs text-muted">{"Review lists show recorded mistakes or fewer than ten observations. They do not assign a calendar due date."}</p> }
    </section> }
}

#[derive(Properties, PartialEq)]
pub struct RecognitionTableProps {
    pub items: Vec<RecognitionRow>,
    #[prop_or_default]
    pub review: bool,
}

#[function_component(RecognitionTable)]
pub fn recognition_table(props: &RecognitionTableProps) -> Html {
    let rows = props
        .items
        .iter()
        .filter(|row| !props.review || row.interrupted || row.needs_review)
        .collect::<Vec<_>>();
    html! { <section class={CARD}><h2 class={Typography::Heading.class()}>{if props.review { "Recognition review" } else { "Recognition progress" }}</h2><p class="mt-1 text-xs text-muted">{"Lifetime evidence, independent of the reporting period above. Item IDs identify the saved evidence."}</p>
        <div class="mt-4 divide-y divide-line">{for rows.iter().map(|row| {
            let status = if row.interrupted { "Streak interrupted".into() } else if row.needs_review { "Review indicated".into() } else if row.acquired { "Recognized".into() } else { format!("Stage {} of 7", row.stage) };
            html! {
                <article
                    key={format!("{}:{}", row.domain, row.item_id)}
                    class="flex flex-wrap items-center justify-between gap-3 py-3"
                >
                    <div>
                        <h3 class="text-sm font-medium">
                            {format!("{} {}", row.domain, row.item_id)}
                        </h3>
                        <p class="mt-1 text-xs text-muted">
                            {format!("{} daily credits ? Last qualifying day: {}", row.current_correct, row.last_qualified_day.as_deref().unwrap_or("None"))}
                        </p>
                    </div>
                    <span class="rounded-full border border-line bg-raised px-3 py-1 text-xs">
                        {status}
                    </span>
                </article>
            }
        })}</div>
        if rows.is_empty() { <p class="py-8 text-center text-sm text-muted">{if props.review { "No recognition review indicators on this page." } else { "No qualifying recognition evidence recorded." }}</p> }
    </section> }
}
