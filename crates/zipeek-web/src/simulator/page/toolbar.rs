use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::IconButton;
use zipeek_ui::progress::*;

use crate::simulator::task::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SimulatorTab {
    Targets,
    Learning,
    Timing,
    Exercises,
    Games,
}

impl SimulatorTab {
    const ALL: [Self; 5] = [
        Self::Targets,
        Self::Learning,
        Self::Timing,
        Self::Exercises,
        Self::Games,
    ];

    fn icon(self) -> IconData {
        match self {
            Self::Targets => IconData::LUCIDE_TARGET,
            Self::Learning => IconData::LUCIDE_GRADUATION_CAP,
            Self::Timing => IconData::LUCIDE_CLOCK,
            Self::Exercises => IconData::LUCIDE_BOOK_OPEN,
            Self::Games => IconData::LUCIDE_GAMEPAD_2,
        }
    }

    const fn title(self) -> &'static str {
        match self {
            Self::Targets => "Targets",
            Self::Learning => "Learning",
            Self::Timing => "Timing",
            Self::Exercises => "Exercises",
            Self::Games => "Games",
        }
    }
}

#[derive(Properties, PartialEq)]
pub struct SimulatorToolbarProps {
    pub active_tab: SimulatorTab,
    pub on_tab: Callback<SimulatorTab>,
    pub phase: TaskPhase,
    pub stage: SimulatorStage,
    pub progress: usize,
    pub can_start: bool,
    pub on_report: Callback<MouseEvent>,
    pub on_stop: Callback<MouseEvent>,
    pub on_preview: Callback<MouseEvent>,
    pub on_run: Callback<MouseEvent>,
}

#[function_component(SimulatorToolbar)]
pub fn simulator_toolbar(props: &SimulatorToolbarProps) -> Html {
    let running = matches!(props.phase, TaskPhase::Running | TaskPhase::Stopping);
    let action_class = classes!(
        "grid",
        "size-9",
        "shrink-0",
        "place-items-center",
        "rounded-lg",
        "border",
        "border-line",
        "hover:bg-raised",
        "disabled:opacity-40",
        "focus-visible:outline-2",
        "focus-visible:outline-accent",
    );
    let progress_title = match props.phase {
        TaskPhase::Stopping => format!("Stopping · {}%", props.progress),
        _ => format!("{} · {}%", props.stage.label(), props.progress),
    };
    let report_title = match props.phase {
        TaskPhase::Complete => "Execution report · Completed",
        TaskPhase::Failed => "Execution report · Failed",
        TaskPhase::Stopped => "Execution report · Stopped",
        _ => "Execution report",
    };
    let report_class = classes!(
        action_class.clone(),
        if props.phase == TaskPhase::Failed {
            "text-danger"
        } else {
            "text-ink"
        },
    );
    let report_icon = if props.phase == TaskPhase::Failed {
        IconData::LUCIDE_ALERT_TRIANGLE
    } else {
        IconData::LUCIDE_FILE_TEXT
    };
    html! {
        <>
            <div
                class="flex flex-wrap items-center gap-2 border-b border-line"
                data-simulator-toolbar=""
            >
                <nav
                    aria-label="Simulation workflow"
                    class="flex min-w-0 flex-wrap gap-1"
                >
                    {for SimulatorTab::ALL.into_iter().map(|tab| {
                        let selected = props.active_tab == tab;
                        let onclick = props.on_tab.reform(move |_: MouseEvent| tab);
                        let class = classes!(
                            "inline-flex", "items-center", "gap-2", "border-b-2",
                            "px-2", "py-2", "text-sm", "font-semibold",
                            "focus-visible:outline-2", "focus-visible:outline-accent",
                            if selected {
                                classes!("border-accent", "text-ink")
                            } else {
                                classes!("border-transparent", "text-muted", "hover:text-ink")
                            },
                        );
                        html! {
                            <button
                                key={tab.title()}
                                type="button"
                                aria-current={if selected { Some("page") } else { None }}
                                {onclick}
                                {class}
                            >
                                <Icon
                                    data={tab.icon()}
                                    width="16px"
                                    height="16px"
                                />
                                {tab.title()}
                            </button>
                        }
                    })}
                </nav>
                <div
                    class="ml-auto flex shrink-0 items-center gap-2"
                    aria-label="Simulation actions"
                >
                    <IconButton
                        on_click={props.on_report.clone()}
                        disabled={props.phase == TaskPhase::Idle}
                        title={report_title}
                        label="Open execution report"
                        class={report_class}
                        icon={report_icon}
                        width="17px"
                        height="17px"
                    />
                    if running {
                        <IconButton
                            on_click={props.on_stop.clone()}
                            disabled={props.phase == TaskPhase::Stopping}
                            title="Stop simulation"
                            label="Stop simulation"
                            class={classes!(action_class.clone(), "text-danger")}
                            icon={IconData::LUCIDE_SQUARE}
                            width="17px"
                            height="17px"
                        />
                    } else {
                        <IconButton
                            on_click={props.on_preview.clone()}
                            disabled={!props.can_start}
                            title="Preview simulation without writing history"
                            label="Preview simulation"
                            class={action_class.clone()}
                            icon={IconData::LUCIDE_EYE}
                            width="17px"
                            height="17px"
                        />
                        <IconButton
                            on_click={props.on_run.clone()}
                            disabled={!props.can_start}
                            title="Run simulation"
                            label="Run learning simulator"
                            class="grid size-9 shrink-0 place-items-center rounded-lg bg-brand-action text-white focus-visible:outline-2 focus-visible:outline-accent disabled:opacity-40"
                            icon={IconData::LUCIDE_PLAY}
                            width="17px"
                            height="17px"
                        />
                    }
                </div>
            </div>
            if running {
                <LinearProgress
                    label="Simulation progress"
                    maximum="100"
                    value={props.progress.to_string()}
                    value_text={progress_title.clone()}
                    title={progress_title}
                    tabindex="0"
                    class="h-1.5 overflow-hidden rounded-full bg-raised focus-visible:outline-2 focus-visible:outline-accent"
                    data={DataAttributes::default().with("data-simulator-status", "")}
                >
                    <ScaledProgressFill
                        class="h-full w-full origin-left rounded-full bg-accent transition-transform duration-300 ease-linear motion-reduce:transition-none"
                        fraction={props.progress as f64 / 100.0}
                    />
                </LinearProgress>
            }
        </>
    }
}
