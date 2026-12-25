use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::*;
use zipeek_ui::typography::Typography;

use super::super::state::*;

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
        <section
            class="m-auto w-full max-w-md space-y-4 rounded-2xl border border-line bg-surface p-5"
            aria-label="Icon Pairs results"
        >
            <h2 class="text-center text-lg font-semibold">{"Game results"}</h2>
            <div
                class="grid grid-cols-3 gap-2"
                data-icon-pairs-summary-outcomes=""
            >
                {for outcomes.into_iter().map(|(label, count, icon, color)| html! {
                    <div
                        class="flex flex-col items-center gap-2 rounded-lg bg-raised p-3"
                        title={label}
                        aria-label={format!("{label}: {count}")}
                    >
                        <Icon
                            data={icon}
                            width="24px"
                            height="24px"
                            class={color}
                        />
                        <strong
                            class="text-xl tabular-nums"
                            data-outcome-count={label}
                        >{count}</strong>
                    </div>
                })}
            </div>
            if props.reason == Termination::NoBoard {
                <p
                    role="alert"
                    class={Typography::BodyMuted.class()}
                >{"No compatible next round could be generated."}</p>
            }
            <div class="flex justify-center gap-2">
                if props.can_review {
                    <IconButton
                        variant={ButtonVariant::IconOutline}
                        label="Review difficult pairs"
                        title="Review difficult pairs"
                        on_click={props.on_review.clone()}
                        data={DataAttributes::default().with("data-icon-pairs-summary-review", "")}
                        icon={IconData::LUCIDE_ROTATE_CCW}
                        width="20px"
                        height="20px"
                    />
                }
                <IconButton
                    variant={ButtonVariant::IconPrimary}
                    label="Game settings"
                    title="Game settings"
                    on_click={props.on_setup.clone()}
                    icon={IconData::LUCIDE_SETTINGS}
                    width="20px"
                    height="20px"
                />
                <IconButton
                    variant={ButtonVariant::IconOutline}
                    label="Exit"
                    title="Exit"
                    on_click={props.on_exit.clone()}
                    icon={IconData::LUCIDE_LOG_OUT}
                    width="20px"
                    height="20px"
                />
            </div>
        </section>
    }
}
