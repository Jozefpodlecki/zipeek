use yew::prelude::*;
use yew_icons::{Icon, IconData};

use super::super::state::{Termination, Totals};

#[derive(Properties, PartialEq)]
pub struct SessionSummaryProps {
    pub totals: Totals,
    pub reason: Termination,
    pub on_setup: Callback<MouseEvent>,
    pub on_exit: Callback<MouseEvent>,
    pub can_review: bool,
    pub on_review: Callback<MouseEvent>,
}

#[function_component(SessionSummary)]
pub fn session_summary(props: &SessionSummaryProps) -> Html {
    let totals = &props.totals;
    let outcomes = [
        (
            "Independent matches",
            totals.matched.saturating_sub(totals.assisted),
            IconData::LUCIDE_CHECK,
            "text-brand-action",
        ),
        (
            "Assisted matches",
            totals.assisted,
            IconData::LUCIDE_LIGHTBULB,
            "text-accent",
        ),
        (
            "Failed pairs",
            totals.failed,
            IconData::LUCIDE_X,
            "text-danger",
        ),
    ];
    html! {
        <section class="m-auto w-full max-w-md space-y-4 rounded-2xl border border-line bg-surface p-5" aria-label="Icon Pairs results">
            <h2 class="text-center text-lg font-semibold">{"Game results"}</h2>
            <div class="grid grid-cols-3 gap-2" data-icon-pairs-summary-outcomes="">
                {for outcomes.into_iter().map(|(label, count, icon, color)| html! {
                    <div class="flex flex-col items-center gap-2 rounded-lg bg-raised p-3" title={label} aria-label={format!("{label}: {count}")}>
                        <Icon data={icon} width="24px" height="24px" class={color} />
                        <strong class="text-xl tabular-nums" data-outcome-count={label}>{count}</strong>
                    </div>
                })}
            </div>
            if props.reason == Termination::NoBoard {
                <p role="alert" class="text-sm text-muted">{"No compatible next round could be generated."}</p>
            }
            <div class="flex justify-center gap-2">
                if props.can_review {
                    <button type="button" data-icon-pairs-summary-review="" class="grid size-11 place-items-center rounded-lg border border-line hover:bg-raised focus-visible:outline-2 focus-visible:outline-accent" aria-label="Review difficult pairs" title="Review difficult pairs" onclick={props.on_review.clone()}>
                        <Icon data={IconData::LUCIDE_ROTATE_CCW} width="20px" height="20px" />
                    </button>
                }
                <button type="button" class="grid size-11 place-items-center rounded-lg bg-brand-action text-white focus-visible:outline-2 focus-visible:outline-accent" aria-label="Game settings" title="Game settings" onclick={props.on_setup.clone()}>
                    <Icon data={IconData::LUCIDE_SETTINGS} width="20px" height="20px" />
                </button>
                <button type="button" class="grid size-11 place-items-center rounded-lg border border-line hover:bg-raised focus-visible:outline-2 focus-visible:outline-accent" aria-label="Exit" title="Exit" onclick={props.on_exit.clone()}>
                    <Icon data={IconData::LUCIDE_LOG_OUT} width="20px" height="20px" />
                </button>
            </div>
        </section>
    }
}
