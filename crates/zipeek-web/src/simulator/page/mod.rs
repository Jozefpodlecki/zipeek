use crate::shared::ui::{ConfirmationActionPresentation, ConfirmationDialog, Drawer};
use web_sys::HtmlInputElement;

mod range_field;
mod setup;
use chrono::{Duration, Utc};
use setup::RunSpecification;
mod recognition_distribution;
mod results;
mod run_log;

use range_field::{RangeField, RangeFieldIcon};
use recognition_distribution::RecognitionDistribution;
pub use results::{ExecutionReport, report_state_icon, report_stop_action};
use yew::prelude::*;
use yew_icons::{Icon, IconData};

use crate::simulator::engine::EXERCISES;
use crate::simulator::engine::GAMES;
use crate::simulator::engine::ScenarioConfiguration;
use crate::simulator::task::TaskPhase;
use crate::simulator::task::{RunMode, SimulatorTaskContext};

fn rebalance(weights: [u8; 7], selected: usize, value: u8) -> [u8; 7] {
    let available = 100_usize - usize::from(value);
    let existing = weights
        .iter()
        .enumerate()
        .filter(|(index, _)| *index != selected)
        .map(|(_, weight)| usize::from(*weight))
        .sum::<usize>();
    let mut next = [0_u8; 7];
    next[selected] = value;
    let mut fractions = Vec::with_capacity(6);
    let mut allocated = 0;
    for index in 0..7 {
        if index == selected {
            continue;
        }
        let numerator = if existing == 0 {
            available
        } else {
            usize::from(weights[index]) * available
        };
        let denominator = if existing == 0 { 6 } else { existing };
        next[index] = (numerator / denominator) as u8;
        allocated += usize::from(next[index]);
        fractions.push((index, numerator % denominator));
    }
    fractions.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    for (index, _) in fractions.into_iter().take(available - allocated) {
        next[index] += 1;
    }
    next
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SimulatorTab {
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

#[derive(Clone, Copy, PartialEq, Eq)]
enum ExerciseGroup {
    Vocabulary,
    Sentences,
    ListeningSpeaking,
    Comprehension,
}

impl ExerciseGroup {
    const ALL: [Self; 4] = [
        Self::Vocabulary,
        Self::Sentences,
        Self::ListeningSpeaking,
        Self::Comprehension,
    ];

    const fn title(self) -> &'static str {
        match self {
            Self::Vocabulary => "Vocabulary and Hanzi",
            Self::Sentences => "Sentences",
            Self::ListeningSpeaking => "Listening and speaking",
            Self::Comprehension => "Comprehension",
        }
    }

    fn includes(self, slug: &str) -> bool {
        let group = match slug {
            "sentence-builder"
            | "sentence-translation"
            | "fill-blank"
            | "sentence-transformation"
            | "spot-mistake" => Self::Sentences,
            "listening-choice" | "audio-dictation" | "speaking" => Self::ListeningSpeaking,
            "story-builder"
            | "reading-comprehension"
            | "conversation-practice"
            | "dialogue-response" => Self::Comprehension,
            _ => Self::Vocabulary,
        };
        self == group
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum SimulatorDrawer {
    #[default]
    Closed,
    Execution,
    ConfirmRun,
}

#[function_component(LearningSimulator)]
pub fn learning_simulator() -> Html {
    let configuration = use_state(|| ScenarioConfiguration {
        repeated_practice: true,
        practice_duration_minutes: 15,
        ..ScenarioConfiguration::default()
    });
    let exercise_group = use_state(|| ExerciseGroup::Vocabulary);
    let active_tab = use_state(|| SimulatorTab::Targets);
    let drawer = use_state(SimulatorDrawer::default);
    let seed_text = use_state(|| ScenarioConfiguration::default().seed.to_string());
    let end_date = use_state(|| {
        (Utc::now() - Duration::days(1))
            .format("%Y-%m-%d")
            .to_string()
    });
    let specification = RunSpecification::parse(*configuration, &seed_text, &end_date, Utc::now());
    let validation_error = specification.as_ref().err().cloned();
    let task = use_context::<SimulatorTaskContext>()
        .expect("Learning Simulator requires its app-level task provider");
    let running = matches!(task.state.phase, TaskPhase::Running | TaskPhase::Stopping);
    {
        let task = task.clone();
        use_effect_with((), move |_| {
            task.set_simulator_visible(true);
            move || task.set_simulator_visible(false)
        });
    }

    let on_months = {
        let configuration = configuration.clone();
        Callback::from(move |months: usize| {
            configuration.set(ScenarioConfiguration {
                months: months as u8,
                ..*configuration
            });
        })
    };
    let on_vocabulary = {
        let configuration = configuration.clone();
        Callback::from(move |vocabulary_items| {
            configuration.set(ScenarioConfiguration {
                vocabulary_items,
                ..*configuration
            });
        })
    };
    let on_hanzi = {
        let configuration = configuration.clone();
        Callback::from(move |hanzi_items| {
            configuration.set(ScenarioConfiguration {
                hanzi_items,
                ..*configuration
            });
        })
    };
    let on_radicals = {
        let configuration = configuration.clone();
        Callback::from(move |radical_items| {
            configuration.set(ScenarioConfiguration {
                radical_items,
                ..*configuration
            });
        })
    };
    let on_grammar = {
        let configuration = configuration.clone();
        Callback::from(move |grammar_items| {
            configuration.set(ScenarioConfiguration {
                grammar_items,
                ..*configuration
            });
        })
    };
    let on_session_spacing = {
        let configuration = configuration.clone();
        Callback::from(move |value: usize| {
            configuration.set(ScenarioConfiguration {
                session_spacing_hours: value as u8,
                ..*configuration
            });
        })
    };
    let on_practice_duration = {
        let configuration = configuration.clone();
        Callback::from(move |value: usize| {
            configuration.set(ScenarioConfiguration {
                practice_duration_minutes: value as u8,
                ..*configuration
            });
        })
    };
    let on_revisit_min = {
        let configuration = configuration.clone();
        Callback::from(move |value: usize| {
            configuration.set(ScenarioConfiguration {
                revisit_min_days: value as u8,
                revisit_max_days: configuration.revisit_max_days.max(value as u8),
                ..*configuration
            });
        })
    };
    let on_revisit_max = {
        let configuration = configuration.clone();
        Callback::from(move |value: usize| {
            configuration.set(ScenarioConfiguration {
                revisit_max_days: value as u8,
                revisit_min_days: configuration.revisit_min_days.min(value as u8),
                ..*configuration
            });
        })
    };
    let on_small_preset = {
        let configuration = configuration.clone();
        Callback::from(move |_: MouseEvent| {
            configuration.set(ScenarioConfiguration {
                months: 1,
                vocabulary_items: 25,
                hanzi_items: 25,
                radical_items: 5,
                grammar_items: 5,
                ..*configuration
            });
        })
    };
    let on_seed = {
        let seed_text = seed_text.clone();
        Callback::from(move |event: InputEvent| {
            if let Some(input) = event.target_dyn_into::<HtmlInputElement>() {
                seed_text.set(input.value());
            }
        })
    };
    let on_end_date = {
        let end_date = end_date.clone();
        Callback::from(move |event: Event| {
            if let Some(input) = event.target_dyn_into::<HtmlInputElement>() {
                end_date.set(input.value());
            }
        })
    };
    let on_preset = {
        let configuration = configuration.clone();
        Callback::from(move |weights: [u8; 7]| {
            configuration.set(ScenarioConfiguration {
                stage_weights: weights,
                ..*configuration
            });
        })
    };
    let on_recognition_weight = {
        let configuration = configuration.clone();
        Callback::from(move |(index, value): (usize, usize)| {
            configuration.set(ScenarioConfiguration {
                stage_weights: rebalance(configuration.stage_weights, index, value as u8),
                ..*configuration
            });
        })
    };
    let on_exercise_weight = {
        let configuration = configuration.clone();
        Callback::from(move |(index, value): (usize, usize)| {
            let mut activity_distribution = configuration.activity_distribution;
            activity_distribution.exercises[index] = value as u16;
            configuration.set(ScenarioConfiguration {
                activity_distribution,
                ..*configuration
            });
        })
    };
    let on_game_weight = {
        let configuration = configuration.clone();
        Callback::from(move |(index, value): (usize, usize)| {
            let mut activity_distribution = configuration.activity_distribution;
            activity_distribution.games[index] = value as u16;
            configuration.set(ScenarioConfiguration {
                activity_distribution,
                ..*configuration
            });
        })
    };
    let on_generate = {
        let specification = specification.clone();
        let task = task.clone();
        let drawer = drawer.clone();
        Callback::from(move |_: ()| {
            if let Ok(specification) = &specification {
                task.start(
                    specification.configuration,
                    specification.end_at,
                    RunMode::Replace,
                );
                drawer.set(SimulatorDrawer::Execution);
            }
        })
    };
    let on_preview = {
        let specification = specification.clone();
        let task = task.clone();
        let drawer = drawer.clone();
        Callback::from(move |_: MouseEvent| {
            if let Ok(specification) = &specification {
                task.start(
                    specification.configuration,
                    specification.end_at,
                    RunMode::Preview,
                );
                drawer.set(SimulatorDrawer::Execution);
            }
        })
    };
    let on_close = {
        let drawer = drawer.clone();
        Callback::from(move |_: ()| drawer.set(SimulatorDrawer::Closed))
    };
    let open_execution = {
        let drawer = drawer.clone();
        Callback::from(move |_: MouseEvent| drawer.set(SimulatorDrawer::Execution))
    };
    let confirm_run = {
        let drawer = drawer.clone();
        Callback::from(move |_: MouseEvent| drawer.set(SimulatorDrawer::ConfirmRun))
    };
    let run_configuration = task.state.configuration.unwrap_or_else(|| {
        specification
            .as_ref()
            .map(|spec| spec.configuration)
            .unwrap_or(*configuration)
    });
    let on_stop = {
        let task = task.clone();
        Callback::from(move |_: MouseEvent| task.stop())
    };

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
        "focus-visible:outline-accent"
    );
    let progress_title = match task.state.phase {
        TaskPhase::Stopping => format!("Stopping · {}%", task.state.progress),
        _ => format!("{} · {}%", task.state.stage.label(), task.state.progress),
    };
    let report_title = match task.state.phase {
        TaskPhase::Complete => "Execution report · Completed",
        TaskPhase::Failed => "Execution report · Failed",
        TaskPhase::Stopped => "Execution report · Stopped",
        _ => "Execution report",
    };

    html! {
        <section data-learning-simulator="" class="min-w-0 space-y-3">
            <div class="flex flex-wrap items-center gap-2 border-b border-line" data-simulator-toolbar="">
                <nav aria-label="Simulation workflow" class="flex min-w-0 flex-wrap gap-1">
                    {for SimulatorTab::ALL.into_iter().map(|tab| {
                        let selected = *active_tab == tab;
                        let active_tab = active_tab.clone();
                        let onclick = Callback::from(move |_: MouseEvent| active_tab.set(tab));
                        html! {
                            <button
                                key={tab.title()}
                                type="button"
                                aria-current={if selected { Some("page") } else { None }}
                                {onclick}
                                class={classes!(
                                    "inline-flex", "items-center", "gap-2", "border-b-2",
                                    "px-2", "py-2", "text-sm", "font-semibold",
                                    "focus-visible:outline-2", "focus-visible:outline-accent",
                                    if selected { classes!("border-accent", "text-ink") } else { classes!("border-transparent", "text-muted", "hover:text-ink") },
                                )}
                            >
                                <Icon data={tab.icon()} width="16px" height="16px" />
                                {tab.title()}
                            </button>
                        }
                    })}
                </nav>
                <div class="ml-auto flex shrink-0 items-center gap-2" aria-label="Simulation actions">
                    <button type="button" onclick={open_execution} disabled={task.state.phase == TaskPhase::Idle}
                        title={report_title} aria-label="Open execution report" class={classes!(action_class.clone(), if task.state.phase == TaskPhase::Failed { "text-danger" } else { "text-ink" })}>
                        <Icon data={if task.state.phase == TaskPhase::Failed { IconData::LUCIDE_ALERT_TRIANGLE } else { IconData::LUCIDE_FILE_TEXT }} width="17px" height="17px" />
                    </button>
                    if running {
                        <button type="button" onclick={on_stop.clone()} disabled={task.state.phase == TaskPhase::Stopping}
                            title="Stop simulation" aria-label="Stop simulation" class={classes!(action_class.clone(), "text-danger")}>
                            <Icon data={IconData::LUCIDE_SQUARE} width="17px" height="17px" />
                        </button>
                    } else {
                        <button type="button" onclick={on_preview} disabled={validation_error.is_some()}
                            title="Preview simulation without writing history" aria-label="Preview simulation" class={action_class.clone()}>
                            <Icon data={IconData::LUCIDE_EYE} width="17px" height="17px" />
                        </button>
                        <button type="button" onclick={confirm_run} disabled={validation_error.is_some()}
                            title="Run simulation" aria-label="Run learning simulator"
                            class="grid size-9 shrink-0 place-items-center rounded-lg bg-brand-action text-white focus-visible:outline-2 focus-visible:outline-accent disabled:opacity-40">
                            <Icon data={IconData::LUCIDE_PLAY} width="17px" height="17px" />
                        </button>
                    }
                </div>
            </div>
            if running {
                <div data-simulator-status="" role="progressbar" aria-label="Simulation progress"
                    aria-valuemin="0" aria-valuemax="100" aria-valuenow={task.state.progress.to_string()}
                    aria-valuetext={progress_title.clone()} title={progress_title} tabindex="0"
                    class="h-1.5 overflow-hidden rounded-full bg-raised focus-visible:outline-2 focus-visible:outline-accent">
                    <div class="h-full w-full origin-left rounded-full bg-accent transition-transform duration-300 ease-linear motion-reduce:transition-none"
                        style={format!("transform: scaleX({:.6})", task.state.progress as f64 / 100.0)} />
                </div>
            }
            if let Some(error) = &validation_error {
                <p id="simulator-validation" role="alert" class="text-sm text-muted">{error}</p>
            }
            <fieldset disabled={running} class="space-y-3 disabled:opacity-50">
            if *active_tab == SimulatorTab::Targets {
            <button type="button" onclick={on_small_preset} class="rounded-lg border border-line px-3 py-2 text-sm hover:bg-raised">{"Small scenario"}</button>
            <div class="grid gap-2 sm:grid-cols-2 xl:grid-cols-3">
                <RangeField label="Months of history" icon={RangeFieldIcon::History} field_id="months" min={1} max={6} step={1} value={usize::from(configuration.months)} on_change={on_months} />
                <RangeField label="Vocabulary" icon={RangeFieldIcon::Vocabulary} field_id="vocabulary" min={0} max={4000} step={25} value={configuration.vocabulary_items} on_change={on_vocabulary} />
                <RangeField label="Hanzi" icon={RangeFieldIcon::Hanzi} field_id="hanzi" min={0} max={4000} step={25} value={configuration.hanzi_items} on_change={on_hanzi} />
                <RangeField label="Radicals" icon={RangeFieldIcon::Radical} field_id="radicals" min={0} max={214} step={1} value={configuration.radical_items} on_change={on_radicals} />
                <RangeField label="Grammar" icon={RangeFieldIcon::Grammar} field_id="grammar" min={0} max={1000} step={5} value={configuration.grammar_items} on_change={on_grammar} />
                <label class="block space-y-1 p-2">
                    <span class="inline-flex items-center gap-2 text-sm font-medium text-ink"><Icon data={IconData::LUCIDE_SLIDERS_HORIZONTAL} width="16px" height="16px" />{"Reproducibility seed"}</span>
                    <input type="text" inputmode="numeric" value={(*seed_text).clone()} oninput={on_seed} aria-describedby={validation_error.as_ref().map(|_| "simulator-validation")}
                        class="w-full rounded-lg border border-line bg-surface px-3 py-2 text-sm tabular-nums text-ink" />
                </label>
                <label class="block space-y-1 p-2"><span class="text-sm font-medium">{"History end date (UTC)"}</span><input type="date" aria-label="Simulation history end date" value={(*end_date).clone()} onchange={on_end_date} class="w-full rounded-lg border border-line bg-surface px-3 py-2 text-sm text-ink" /><span class="block text-xs text-muted">{"The seed, end date and all settings reproduce the same generated scenario."}</span></label>
            </div>
            }
            if *active_tab == SimulatorTab::Timing {
                <section class="space-y-4" aria-label="Simulation timing">
                    <div class="rounded-lg border border-line p-3 space-y-2">
                        <h4 class="text-sm font-semibold text-ink">{"Virtual daily schedule"}</h4>
                        <p class="text-xs text-muted">{"Controls the nominal gap between the three recognition practice slots. The first slot is anchored at 08:00 UTC, with the existing completion-time minute offsets. These are historical timestamps, not real waits."}</p>
                        <RangeField label="Session spacing (hours)" icon={RangeFieldIcon::History} field_id="session-spacing" min={2} max={6} step={1} value={usize::from(configuration.session_spacing_hours)} on_change={on_session_spacing} />
                        <RangeField label="Practice duration (minutes)" icon={RangeFieldIcon::History} field_id="practice-duration" min={0} max={60} step={5} value={usize::from(configuration.practice_duration_minutes)} on_change={on_practice_duration} />
                    </div>
                    <div class="rounded-lg border border-line p-3 space-y-2">
                        <h4 class="text-sm font-semibold text-ink">{"Repeated-practice revision"}</h4>
                        <p class="text-xs text-muted">{"These bounds control when an individual item returns in the repeated-practice schedule. Changing one bound adjusts the other if necessary."}</p>
                        <div class="grid gap-2 sm:grid-cols-2">
                            <RangeField label="Minimum interval (days)" icon={RangeFieldIcon::History} field_id="revisit-min" min={1} max={14} step={1} value={usize::from(configuration.revisit_min_days)} on_change={on_revisit_min} />
                            <RangeField label="Maximum interval (days)" icon={RangeFieldIcon::History} field_id="revisit-max" min={1} max={14} step={1} value={usize::from(configuration.revisit_max_days)} on_change={on_revisit_max} />
                        </div>
                    </div>
                    <div class="rounded-lg border border-line p-3 space-y-1 text-sm">
                        <h4 class="font-semibold text-ink">{"Recognition qualification"}</h4>
                        <p class="text-muted">{"24 simulated hours between qualifying days. The scoring policy is unchanged; no wall-clock cooldown is imposed."}</p>
                    </div>
                </section>
            }
            if *active_tab == SimulatorTab::Learning {
                <p class="text-xs text-muted">{"Repeated learning is included in every UI simulation. Recognition targets remain prescribed; synthetic Knowledge Points are preview-only."}</p>
                <RecognitionDistribution
                    weights={configuration.stage_weights}
                    on_change={on_recognition_weight}
                    on_preset={on_preset.clone()}
                />
            }
            if *active_tab == SimulatorTab::Exercises {
                    <nav aria-label="Exercise categories" class="flex flex-wrap gap-2">
                        {for ExerciseGroup::ALL.into_iter().map(|group| {
                            let selected = *exercise_group == group;
                            let exercise_group = exercise_group.clone();
                            let onclick = Callback::from(move |_: MouseEvent| exercise_group.set(group));
                            html! { <button type="button" {onclick} aria-pressed={selected.to_string()} class={classes!("rounded-lg", "border", "px-3", "py-2", "text-sm", if selected { classes!("border-accent", "bg-raised") } else { classes!("border-line", "text-muted") })}>{group.title()}</button> }
                        })}
                    </nav>
                    <section class="grid gap-2 sm:grid-cols-2" aria-label="Practice exercise weights">
                        <p class="col-span-full text-xs text-muted">{"Relative frequency of each exercise. Zero excludes it from selection."}</p>
                        {for EXERCISES.iter().enumerate().filter(|(_, exercise)| exercise_group.includes(exercise.slug())).map(|(index, exercise)| {
                            let on_weight = on_exercise_weight.clone();
                            let on_change = Callback::from(move |value: usize| on_weight.emit((index, value)));
                            let weight = configuration.activity_distribution.exercises[index];
                            html! {
                                <RangeField key={exercise.slug()}
                                    label={zipeek_exercises::definition::exercise_title(exercise.slug())} icon={RangeFieldIcon::Exercise} field_id={exercise.slug()}
                                    min={0} max={100} step={1} value={usize::from(weight)} compact={true}
                                    on_change={on_change} />
                            }
                        })}
                    </section>
            }
            if *active_tab == SimulatorTab::Games {
                    <section class="grid gap-2 sm:grid-cols-2" aria-label="Game weights">
                        <p class="col-span-full text-xs text-muted">{"Relative frequency of each game. Zero excludes it from selection."}</p>
                        {for GAMES.iter().enumerate().map(|(index, game)| {
                            let on_weight = on_game_weight.clone();
                            let on_change = Callback::from(move |value: usize| on_weight.emit((index, value)));
                            let weight = configuration.activity_distribution.games[index];
                            html! {
                                <RangeField key={game.slug()}
                                    label={game.title()} icon={RangeFieldIcon::Game} field_id={game.slug()}
                                    min={0} max={100} step={1} value={usize::from(weight)} compact={true}
                                    on_change={on_change} />
                            }
                        })}
                    </section>
            }
            </fieldset>
            {match *drawer {
                SimulatorDrawer::Closed => Html::default(),
                SimulatorDrawer::Execution => html! {
                    <Drawer key="execution" title="Execution report" wide={true} on_close={on_close.clone()}
                        independent_content_scroll={true} title_suffix={report_state_icon(&task.state)} header_actions={report_stop_action(&task.state, on_stop.clone())}>
                        <ExecutionReport configuration={run_configuration} task={task.state.clone()} />
                    </Drawer>
                },
                SimulatorDrawer::ConfirmRun => html! {
                    <ConfirmationDialog title="Replace learning history?"
                        description="Existing learning history will be erased after preflight and generation succeed."
                        confirm_label="Start simulation" action_presentation={ConfirmationActionPresentation::Simulation}
                        on_confirm={on_generate} on_cancel={on_close} confirm_test_id={Some(AttrValue::from("simulator-run"))}>
                        <div data-simulator-confirm-summary="" class="grid grid-cols-2 gap-2 sm:grid-cols-3">
                            {for [
                                (IconData::LUCIDE_CLOCK, format!("{} {}", configuration.months, if configuration.months == 1 { "month" } else { "months" })),
                                (IconData::LUCIDE_BOOK_OPEN, format!("{} vocabulary", configuration.vocabulary_items)),
                                (IconData::LUCIDE_PENCIL, format!("{} Hanzi", configuration.hanzi_items)),
                                (IconData::LUCIDE_PUZZLE, format!("{} radicals", configuration.radical_items)),
                                (IconData::LUCIDE_GRADUATION_CAP, format!("{} grammar", configuration.grammar_items)),
                            ].into_iter().map(|(icon, label)| html! {
                                <div class="flex min-w-0 items-center gap-2 rounded-lg border border-line bg-raised px-3 py-2 text-sm text-ink">
                                    <Icon data={icon} width="18px" height="18px" class="shrink-0 text-accent" />
                                    <span class="min-w-0 break-words">{label}</span>
                                </div>
                            })}
                        </div>
                        <p class="flex items-start gap-2 border-t border-line pt-3 text-sm text-muted">
                            <Icon data={IconData::LUCIDE_ALERT_TRIANGLE} width="18px" height="18px" class="mt-0.5 shrink-0 text-accent" />
                            {"Stopping or failure after replacement begins may leave partial data."}
                        </p>
                    </ConfirmationDialog>
                },
            }}
        </section>
    }
}
