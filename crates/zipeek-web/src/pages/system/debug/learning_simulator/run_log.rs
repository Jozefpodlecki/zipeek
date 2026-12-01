use yew::prelude::*;

use crate::components::learning_simulator_task::RunMilestone;

#[derive(Properties, PartialEq)]
pub(super) struct RunLogProps {
    pub milestones: Vec<RunMilestone>,
}

#[function_component(RunLog)]
pub(super) fn run_log(props: &RunLogProps) -> Html {
    html! {
        <section data-simulator-run-log="" aria-label="Simulation execution log"
            class="rounded-xl border border-line bg-surface p-3">
            <div class="flex items-center justify-between gap-2">
                <h4 class="text-sm font-semibold text-ink">{"Execution"}</h4>
                <span class="text-xs tabular-nums text-muted">{format!("{} checkpoints", props.milestones.len())}</span>
            </div>
            <ol class="mt-2 max-h-60 space-y-1 overflow-y-auto font-mono text-xs text-muted">
                {for props.milestones.iter().map(|milestone| html! {
                    <li class="flex items-start gap-3 border-b border-line/50 py-1">
                        <span class="w-9 shrink-0 text-right tabular-nums text-accent">{format!("{}%", milestone.progress)}</span>
                        <span class="w-20 shrink-0 font-semibold text-ink">{milestone.stage}</span>
                        <span class="min-w-0 break-words">{&milestone.detail}</span>
                    </li>
                })}
            </ol>
        </section>
    }
}
