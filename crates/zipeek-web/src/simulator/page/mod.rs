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
use results::ResultsPanel;
use yew::prelude::*;
use yew_icons::{Icon, IconData};

use crate::simulator::task::SimulatorTaskContext;
use crate::simulator::task::TaskPhase;
use crate::simulator::engine::EXERCISES;
use crate::simulator::engine::GAMES;
use crate::simulator::engine::ScenarioConfiguration;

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
    Results,
}

impl SimulatorTab {
    const ALL: [Self; 5] = [
        Self::Targets,
        Self::Recognition,
        Self::Exercises,
        Self::Games,
        Self::Results,
    ];

    const fn title(self) -> &'static str {
        match self {
            Self::Targets => "Targets",
            Self::Recognition => "Recognition",
            Self::Exercises => "Exercises",
            Self::Games => "Games",
            Self::Results => "Results",
        }
    }

    const fn icon(self) -> IconData {
        match self {
            Self::Targets => IconData::LUCIDE_SLIDERS_HORIZONTAL,
            Self::Recognition => IconData::LUCIDE_GRADUATION_CAP,
            Self::Exercises => IconData::LUCIDE_PUZZLE,
            Self::Games => IconData::LUCIDE_GAMEPAD_2,
            Self::Results => IconData::LUCIDE_ACTIVITY,
        }
    }
}

#[function_component(LearningSimulator)]
pub fn learning_simulator() -> Html {
    let configuration = use_state(ScenarioConfiguration::default);
    let active_tab = use_state(|| SimulatorTab::Targets);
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
        let set_visible = task.set_simulator_visible.clone();
        use_effect_with((), move |_| {
            set_visible.emit(true);
            move || set_visible.emit(false)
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
        let start = task.start.clone();
        let active_tab = active_tab.clone();
        Callback::from(move |_: MouseEvent| {
            if let Ok(specification) = &specification {
                start.emit((specification.configuration, specification.end_at));
                active_tab.set(SimulatorTab::Results);
            }
        })
    };
    let on_stop = {
        let stop = task.stop.clone();
        Callback::from(move |_: MouseEvent| stop.emit(()))
    };

    html! {
        <section data-learning-simulator="" class="min-h-0 flex-1 space-y-5 pb-6">
            <div class="flex flex-wrap items-center justify-between gap-3">
                <div class="flex items-center gap-2">
                    <Icon data={IconData::LUCIDE_SLIDERS_HORIZONTAL} width="20px" height="20px" />
                    <h3 class="text-lg font-semibold text-ink">{"Learning Simulator"}</h3>
                </div>
                if running {
                    <div class="flex items-center gap-2">
                        <div class="flex items-center gap-2" data-simulator-header-progress="">
                            <span class="text-xs font-medium text-muted">{"Simulating"}</span>
                            <div class="h-1.5 w-20 overflow-hidden rounded-full bg-raised" role="progressbar"
                                aria-label="Simulation progress" aria-valuemin="0" aria-valuemax="100"
                                aria-valuenow={task.state.progress.to_string()}>
                                <div class="h-full rounded-full bg-accent transition-[width] duration-200"
                                    style={format!("width: {}%", task.state.progress)} />
                            </div>
                            <output class="w-10 text-right text-xs tabular-nums text-muted">{format!("{}%", task.state.progress)}</output>
                        </div>
                        <button type="button" onclick={on_stop.clone()} disabled={task.state.phase == TaskPhase::Stopping}
                            aria-label="Stop simulation" title="Stop simulation"
                            class="inline-flex size-10 items-center justify-center rounded-lg bg-brand-action text-white disabled:opacity-50 focus-visible:outline-2 focus-visible:outline-accent">
                            <Icon data={IconData::LUCIDE_SQUARE} width="19px" height="19px" />
                        </button>
                    </div>
                } else {
                    <button type="button" onclick={on_generate.clone()} disabled={validation_error.is_some()} aria-label="Run learning simulator" title="Run learning simulator"
                        class="inline-flex size-10 items-center justify-center rounded-lg bg-brand-action text-white focus-visible:outline-2 focus-visible:outline-accent">
                        <Icon data={IconData::LUCIDE_PLAY} width="19px" height="19px" />
                    </button>
                }
            </div>
            <div class="rounded-xl border border-line bg-raised p-4 text-sm" data-simulator-configuration-summary="">
                <p class="font-medium">{format!("{} months ? {} vocabulary ? {} Hanzi ? {} radicals ? {} grammar", configuration.months, configuration.vocabulary_items, configuration.hanzi_items, configuration.radical_items, configuration.grammar_items)}</p>
                <p class="mt-1 text-xs text-muted">{"Each run clears existing learning history, then records its replacement. Stopping keeps any partial replacement data."}</p>
                <p id="simulator-validation" class="mt-2 text-xs text-muted" role="status">{validation_error.clone().unwrap_or_else(|| "Configuration is ready to run.".into())}</p>
            </div>
            <nav aria-label="Simulation workflow" class="flex flex-wrap gap-2 border-b border-line pb-3">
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
                                "inline-flex", "items-center", "gap-2", "rounded-lg", "border", "border-line",
                                "px-3", "py-2", "text-sm", "font-semibold",
                                "focus-visible:outline-2", "focus-visible:outline-accent",
                                if selected { "border-accent bg-raised text-ink" } else { "bg-surface text-muted hover:bg-raised hover:text-ink" },
                            )}
                        >
                            <Icon data={tab.icon()} width="16px" height="16px" />
                            {tab.title()}
                        </button>
                    }
                })}
            </nav>
            <fieldset disabled={running} class="space-y-3 disabled:opacity-50">
            if *active_tab == SimulatorTab::Targets {
            <div class="grid gap-3 sm:grid-cols-2">
                <RangeField label="Months of history" icon={RangeFieldIcon::History} field_id="months" min={3} max={6} step={1} value={usize::from(configuration.months)} on_change={on_months} />
                <RangeField label="Vocabulary identities" icon={RangeFieldIcon::Vocabulary} field_id="vocabulary" min={0} max={4000} step={25} value={configuration.vocabulary_items} on_change={on_vocabulary} />
                <RangeField label="Hanzi identities" icon={RangeFieldIcon::Hanzi} field_id="hanzi" min={0} max={4000} step={25} value={configuration.hanzi_items} on_change={on_hanzi} />
                <RangeField label="Radical identities" icon={RangeFieldIcon::Radical} field_id="radicals" min={0} max={214} step={1} value={configuration.radical_items} on_change={on_radicals} />
                <RangeField label="Grammar identities" icon={RangeFieldIcon::Grammar} field_id="grammar" min={0} max={1000} step={5} value={configuration.grammar_items} on_change={on_grammar} />
                <label class="block space-y-2 rounded-xl border border-line bg-raised p-3">
                    <span class="inline-flex items-center gap-2 text-sm font-medium text-ink"><Icon data={IconData::LUCIDE_SLIDERS_HORIZONTAL} width="16px" height="16px" />{"Reproducibility seed"}</span>
                    <input type="text" inputmode="numeric" value={(*seed_text).clone()} oninput={on_seed} aria-describedby="simulator-validation"
                        class="w-full rounded-lg border border-line bg-surface px-3 py-2 text-sm tabular-nums text-ink" />
                </label>
                <label class="block space-y-2 rounded-xl border border-line bg-raised p-3"><span class="text-sm font-medium">{"History end date (UTC)"}</span><input type="date" aria-label="Simulation history end date" value={(*end_date).clone()} onchange={on_end_date} class="w-full rounded-lg border border-line bg-surface px-3 py-2 text-sm text-ink" /><span class="block text-xs text-muted">{"The seed, end date and all settings reproduce the same generated scenario."}</span></label>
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
            if *active_tab == SimulatorTab::Results {
                <ResultsPanel configuration={task.state.configuration.unwrap_or(specification.as_ref().map(|spec| spec.configuration).unwrap_or(*configuration))} task={task.state.clone()} />
            } else if let Some(error) = &task.state.error {
                <div role="alert" data-simulator-error="" class="flex items-start gap-3 rounded-xl border border-line bg-raised p-3 text-sm text-ink">
                    <Icon data={IconData::LUCIDE_INFO} width="18px" height="18px" />
                    <div class="min-w-0 space-y-1">
                        <p class="font-semibold">{"Simulation failed"}</p>
                        <p class="break-words text-muted">{error}</p>
                    </div>
                </div>
            }
        </section>
    }
}

