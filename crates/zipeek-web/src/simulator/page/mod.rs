use crate::shared::ui::{ConfirmationDialog, Drawer};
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
pub use results::ExecutionReport;
use results::HistoryReport;
use yew::prelude::*;
use yew_icons::{Icon, IconData};

use crate::simulator::engine::EXERCISES;
use crate::simulator::engine::GAMES;
use crate::simulator::engine::ScenarioConfiguration;
use crate::simulator::task::{RunMode, SimulatorTaskContext};
use crate::simulator::task::TaskPhase;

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
    Recognition,
    Exercises,
    Games,
}

impl SimulatorTab {
    const ALL: [Self; 4] = [
        Self::Targets,
        Self::Recognition,
        Self::Exercises,
        Self::Games,
    ];

    const fn title(self) -> &'static str {
        match self {
            Self::Targets => "Targets",
            Self::Recognition => "Recognition",
            Self::Exercises => "Exercises",
            Self::Games => "Games",
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum SimulatorDrawer {
    #[default]
    Closed,
    Execution,
    History,
    ConfirmRun,
}

#[function_component(LearningSimulator)]
pub fn learning_simulator() -> Html {
    let configuration = use_state(ScenarioConfiguration::default);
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
                task.start(specification.configuration, specification.end_at, RunMode::Replace);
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
                task.start(specification.configuration, specification.end_at, RunMode::Preview);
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
    let open_history = {
        let drawer = drawer.clone();
        Callback::from(move |_: MouseEvent| drawer.set(SimulatorDrawer::History))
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

    html! {
        <section data-learning-simulator="" class="min-w-0 space-y-3">
            <div class="flex flex-wrap items-center justify-between gap-2">
                <h3 class="text-lg font-semibold text-ink">{"Learning Simulator"}</h3>
                <div class="flex flex-wrap items-center gap-2">
                    <button type="button" onclick={open_history} title="Generated history" aria-label="Generated history" class="grid size-10 place-items-center rounded-lg text-muted hover:bg-raised hover:text-ink focus-visible:outline-2 focus-visible:outline-accent"><Icon data={IconData::LUCIDE_HISTORY} width="20px" height="20px" /></button>
                    if running {
                        <button type="button" onclick={on_stop.clone()} disabled={task.state.phase == TaskPhase::Stopping}
                            aria-label="Stop simulation" class="rounded-md border border-line px-3 py-2 text-sm disabled:opacity-50">{"Stop"}</button>
                    } else {
                        <button type="button" onclick={on_preview} disabled={validation_error.is_some()}
                            title="Preview simulation without writing history" aria-label="Preview simulation"
                            class="grid size-10 place-items-center rounded-lg border border-line hover:bg-raised disabled:opacity-40 focus-visible:outline-2 focus-visible:outline-accent">
                            <Icon data={IconData::LUCIDE_EYE} width="20px" height="20px" />
                        </button>
                        <button type="button" onclick={confirm_run} disabled={validation_error.is_some()} aria-label="Run learning simulator"
                            class="inline-flex items-center gap-2 rounded-md bg-brand-action px-3 py-2 text-sm font-medium text-white focus-visible:outline-2 focus-visible:outline-accent disabled:opacity-40">
                            <Icon data={IconData::LUCIDE_PLAY} width="16px" height="16px" />{"Run"}
                        </button>
                    }
                </div>
            </div>
            if let Some(error) = &validation_error {
                <p id="simulator-validation" role="alert" class="text-sm text-muted">{error}</p>
            }
            <nav aria-label="Simulation workflow" class="flex flex-wrap gap-2 border-b border-line">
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
                                "inline-flex", "items-center", "border-b-2",
                                "px-3", "py-2", "text-sm", "font-semibold",
                                "focus-visible:outline-2", "focus-visible:outline-accent",
                                if selected { "border-accent text-ink" } else { "border-transparent text-muted hover:text-ink" },
                            )}
                        >
                            {tab.title()}
                        </button>
                    }
                })}
            </nav>
            <fieldset disabled={running} class="space-y-3 disabled:opacity-50">
            if *active_tab == SimulatorTab::Targets {
            <div class="grid gap-2 sm:grid-cols-2 xl:grid-cols-3">
                <RangeField label="Months of history" icon={RangeFieldIcon::History} field_id="months" min={3} max={6} step={1} value={usize::from(configuration.months)} on_change={on_months} />
                <RangeField label="Vocabulary identities" icon={RangeFieldIcon::Vocabulary} field_id="vocabulary" min={0} max={4000} step={25} value={configuration.vocabulary_items} on_change={on_vocabulary} />
                <RangeField label="Hanzi identities" icon={RangeFieldIcon::Hanzi} field_id="hanzi" min={0} max={4000} step={25} value={configuration.hanzi_items} on_change={on_hanzi} />
                <RangeField label="Radical identities" icon={RangeFieldIcon::Radical} field_id="radicals" min={0} max={214} step={1} value={configuration.radical_items} on_change={on_radicals} />
                <RangeField label="Grammar identities" icon={RangeFieldIcon::Grammar} field_id="grammar" min={0} max={1000} step={5} value={configuration.grammar_items} on_change={on_grammar} />
                <label class="block space-y-1 p-2">
                    <span class="inline-flex items-center gap-2 text-sm font-medium text-ink"><Icon data={IconData::LUCIDE_SLIDERS_HORIZONTAL} width="16px" height="16px" />{"Reproducibility seed"}</span>
                    <input type="text" inputmode="numeric" value={(*seed_text).clone()} oninput={on_seed} aria-describedby={validation_error.as_ref().map(|_| "simulator-validation")}
                        class="w-full rounded-lg border border-line bg-surface px-3 py-2 text-sm tabular-nums text-ink" />
                </label>
                <label class="block space-y-1 p-2"><span class="text-sm font-medium">{"History end date (UTC)"}</span><input type="date" aria-label="Simulation history end date" value={(*end_date).clone()} onchange={on_end_date} class="w-full rounded-lg border border-line bg-surface px-3 py-2 text-sm text-ink" /><span class="block text-xs text-muted">{"The seed, end date and all settings reproduce the same generated scenario."}</span></label>
            </div>
            }
            if *active_tab == SimulatorTab::Recognition {
                <RecognitionDistribution
                    weights={configuration.stage_weights}
                    on_change={on_recognition_weight}
                    on_preset={on_preset.clone()}
                />
            }
            if *active_tab == SimulatorTab::Exercises {
                    <section class="grid gap-2 sm:grid-cols-2" aria-label="Practice exercise weights">
                        <p class="col-span-full text-xs text-muted">{"Relative frequency of each exercise. Zero excludes it from selection."}</p>
                        {for EXERCISES.iter().enumerate().map(|(index, exercise)| {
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
            if task.state.phase != TaskPhase::Idle {
                <button type="button" onclick={open_execution} data-simulator-status=""
                    class="flex w-full items-center justify-between gap-3 border-t border-line py-3 text-left text-sm focus-visible:outline-2 focus-visible:outline-accent">
                    <span>
                        {match task.state.phase {
                            TaskPhase::Running => format!("{} · {}%", task.state.stage.label(), task.state.progress),
                            TaskPhase::Stopping => "Stopping simulation".into(),
                            TaskPhase::Failed => format!("Run failed · {}", task.state.stage.label()),
                            TaskPhase::Stopped => "Run stopped".into(),
                            TaskPhase::Complete if task.state.mode == RunMode::Preview => "Preview ready".into(),
                            TaskPhase::Complete => "Last run verified".into(),
                            TaskPhase::Idle => String::new(),
                        }}
                    </span>
                    <span class="shrink-0 text-muted">{"View execution →"}</span>
                </button>
            }
            {match *drawer {
                SimulatorDrawer::Closed => Html::default(),
                SimulatorDrawer::Execution => html! {
                    <Drawer key="execution" title="Execution report" on_close={on_close.clone()}>
                        <ExecutionReport configuration={run_configuration} task={task.state.clone()} />
                        if running {
                            <button type="button" onclick={on_stop} disabled={task.state.phase == TaskPhase::Stopping} class="mt-3 rounded-md border border-line px-3 py-2 text-sm">{"Stop simulation"}</button>
                        }
                    </Drawer>
                },
                SimulatorDrawer::History => html! {
                    <Drawer key="history" title="Generated history" on_close={on_close.clone()}>
                        <HistoryReport scenario={task.state.scenario.clone()} />
                    </Drawer>
                },
                SimulatorDrawer::ConfirmRun => html! {
                    <ConfirmationDialog title="Replace learning history?"
                        description={format!("Generate {} months of history for {} vocabulary, {} Hanzi, {} radicals and {} grammar identities. Existing learning history will be erased after preflight and generation succeed. Stopping after replacement begins may leave partial data.", configuration.months, configuration.vocabulary_items, configuration.hanzi_items, configuration.radical_items, configuration.grammar_items)}
                        confirm_label="Start simulation" on_confirm={on_generate} on_cancel={on_close} confirm_test_id={Some(AttrValue::from("simulator-run"))} />
                },
            }}
        </section>
    }
}
