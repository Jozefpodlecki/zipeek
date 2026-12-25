use crate::statistics::*;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::Button;
use zipeek_ui::feedback::*;

#[function_component(LearningDiagnostics)]
pub fn learning_diagnostics() -> Html {
    let analysis = use_pedagogy_analysis();
    let busy = matches!(
        &analysis.state,
        AnalysisState::Running | AnalysisState::Paused | AnalysisState::Checking
    );
    let disabled = matches!(
        &analysis.state,
        AnalysisState::Disabled | AnalysisState::DisabledChecked
    );
    let (message, failed) = match &analysis.state {
        AnalysisState::Disabled => (
            "Analysis is disabled with learning recording.".to_owned(),
            false,
        ),
        AnalysisState::Checking => ("Checking worker availability…".to_owned(), false),
        AnalysisState::DisabledChecked => (
            "Worker available · learning analysis disabled.".to_owned(),
            false,
        ),
        AnalysisState::Paused => ("Analysis paused during simulation.".to_owned(), false),
        AnalysisState::Running => (
            "Analysing committed recognition evidence…".to_owned(),
            false,
        ),
        AnalysisState::Ready(result) => (
            format!(
                "Worker available · {} assessed observations · {} supporting observations · {} recognition items",
                result.accepted_attempts(),
                result.supporting_attempts(),
                result.items.len(),
            ),
            false,
        ),
        AnalysisState::Failed(error) => (error.to_string(), true),
    };
    let refresh = analysis.refresh;
    let on_check = Callback::from(move |_: MouseEvent| refresh.emit(()));
    html! {
        <details
            data-learning-technical=""
            class="rounded-xl border border-line bg-surface p-4"
        >
            <summary class="cursor-theme-pointer font-semibold focus-visible:outline-2 focus-visible:outline-accent">
                {"Technical diagnostics"}
            </summary>
            <div class="mt-3 flex flex-wrap items-center gap-3">
                <Button
                    on_click={on_check}
                    disabled={busy}
                    class="inline-flex min-h-10 items-center gap-2 rounded-lg border border-line px-3 text-sm font-semibold hover:bg-raised focus-visible:outline-2 focus-visible:outline-accent disabled:opacity-50"
                    data={DataAttributes::default().with("data-learning-worker-check", "")}
                >
                    <Icon
                        data={IconData::LUCIDE_ACTIVITY}
                        width="16px"
                    />
                    {if disabled { "Check worker" } else { "Refresh analysis" }}
                </Button>
                <div
                    data-learning-worker-status=""
                    class="min-w-0 flex-1"
                >
                    <StatusNotice
                        kind={if failed { StatusKind::Error } else { StatusKind::Information }}
                        message={message}
                    />
                </div>
            </div>
        </details>
    }
}
