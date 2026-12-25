use yew::prelude::*;

use crate::simulator::task::RunMilestone;

#[derive(Properties, PartialEq)]
pub struct RunLogProps {
    pub milestones: Vec<RunMilestone>,
}

#[function_component(RunLog)]
pub fn run_log(props: &RunLogProps) -> Html {
    html! {
        <details
            data-simulator-run-log=""
            aria-label="Simulation execution log"
            class="border-t border-line pt-3"
        >
            <summary class="cursor-theme-pointer text-sm font-medium">{format!("Execution trace ({} checkpoints)", props.milestones.len())}</summary>
            <ol class="mt-2 space-y-1 font-mono text-xs text-muted">
                {for props.milestones.iter().map(|milestone| html! {
                    <li class="flex items-start gap-3 border-b border-line/50 py-1">
                        <span class="w-9 shrink-0 text-right tabular-nums text-accent">{format!("{}%", milestone.progress)}</span>
                        <span class="w-20 shrink-0 font-semibold text-ink">{milestone.stage.label()}</span>
                        <span class="min-w-0 break-words">{&milestone.detail}</span>
                    </li>
                })}
            </ol>
        </details>
    }
}
