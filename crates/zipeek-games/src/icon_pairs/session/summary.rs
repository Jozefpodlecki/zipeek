use yew::prelude::*;
use yew_icons::{Icon, IconData};

use super::super::state::{Termination, Totals};

#[derive(Properties, PartialEq)]
pub struct SessionSummaryProps {
    pub totals: Totals,
    pub reason: Termination,
    pub on_setup: Callback<MouseEvent>,
    pub on_exit: Callback<MouseEvent>,
}

#[function_component(SessionSummary)]
pub fn session_summary(props: &SessionSummaryProps) -> Html {
    let totals = &props.totals;
    let values = [
        ("Completed rounds", totals.rounds, IconData::LUCIDE_REPEAT),
        ("Matched pairs", totals.matched, IconData::LUCIDE_CHECK),
        (
            "Incorrect attempts",
            totals.attempts.saturating_sub(totals.matched),
            IconData::LUCIDE_X,
        ),
    ];
    html! {
        <section class="m-auto w-full max-w-md space-y-4 rounded-2xl border border-line bg-surface p-5" aria-label="Icon Pairs results">
            <div class="grid grid-cols-3 gap-2">
                {for values.into_iter().map(|(label, count, icon)| html! {
                    <div class="flex flex-col items-center gap-2 rounded-lg bg-raised p-3" title={label} aria-label={format!("{label}: {count}")}>
                        <Icon data={icon} width="24px" height="24px" class="text-accent" />
                        <strong class="text-xl tabular-nums">{count}</strong>
                    </div>
                })}
            </div>
            if props.reason == Termination::NoBoard {
                <p role="alert" class="text-sm text-muted">{"No compatible next round could be generated."}</p>
            }
            <div class="flex justify-center gap-2">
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
