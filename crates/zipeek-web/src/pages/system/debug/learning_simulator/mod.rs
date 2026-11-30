use std::rc::Rc;
use web_sys::HtmlInputElement;

mod range_field;

use range_field::RangeField;
use yew::prelude::*;
use yew_icons::{Icon, IconData};

use crate::{
    components::learning_simulator_task::{SimulatorTaskContext, TaskPhase},
    services::learning_simulator::{EXERCISES, GAMES, Scenario, ScenarioConfiguration, SimulatedActivity},
};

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
    Activities,
    Results,
}

impl SimulatorTab {
    const ALL: [Self; 4] = [
        Self::Targets,
        Self::Recognition,
        Self::Activities,
        Self::Results,
    ];

    const fn title(self) -> &'static str {
        match self {
            Self::Targets => "Targets",
            Self::Recognition => "Recognition",
            Self::Activities => "Activities",
            Self::Results => "Results",
        }
    }
}

#[function_component(LearningSimulator)]
pub(super) fn learning_simulator() -> Html {
    let configuration = use_state(ScenarioConfiguration::default);
    let active_tab = use_state(|| SimulatorTab::Targets);
    let task = use_context::<SimulatorTaskContext>()
        .expect("Learning Simulator requires its app-level task provider");
    let running = matches!(task.state.phase, TaskPhase::Running | TaskPhase::Stopping);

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
        let configuration = configuration.clone();
        Callback::from(move |event: InputEvent| {
            let input: HtmlInputElement = event.target_unchecked_into();
            if let Ok(seed) = input.value().parse::<u64>() {
                configuration.set(ScenarioConfiguration {
                    seed,
                    ..*configuration
                });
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
        let configuration = configuration.clone();
        let start = task.start.clone();
        Callback::from(move |_: MouseEvent| start.emit(*configuration))
    };
    let on_stop = {
        let stop = task.stop.clone();
        Callback::from(move |_: MouseEvent| stop.emit(()))
    };

    html! {
        <section data-learning-simulator="" class="min-h-0 flex-1 space-y-5 overflow-y-auto pb-6">
            <div class="flex items-start gap-3">
                <Icon data={IconData::LUCIDE_SLIDERS_HORIZONTAL} width="22px" height="22px" />
                <div>
                    <h3 class="text-lg font-semibold text-ink">{"Learning Simulator"}</h3>

                </div>
            </div>
            <div role="tablist" aria-label="Simulator settings" class="flex flex-wrap gap-1 border-b border-line pb-2">
                {for SimulatorTab::ALL.into_iter().map(|tab| {
                    let selected = *active_tab == tab;
                    let active_tab = active_tab.clone();
                    let onclick = Callback::from(move |_: MouseEvent| active_tab.set(tab));
                    html! {
                        <button
                            key={tab.title()}
                            type="button"
                            role="tab"
                            aria-selected={selected.to_string()}
                            {onclick}
                            class={classes!(
                                "rounded-lg", "px-4", "py-2", "text-sm", "font-semibold",
                                "focus-visible:outline-2", "focus-visible:outline-accent",
                                if selected { "bg-accent text-white" } else { "text-ink hover:bg-raised" },
                            )}
                        >
                            {tab.title()}
                        </button>
                    }
                })}
            </div>
            <fieldset disabled={running} class="space-y-3 disabled:opacity-50">
            if *active_tab == SimulatorTab::Targets {
            <div class="grid gap-3 sm:grid-cols-2">
                <RangeField label="Months of history" min={3} max={6} step={1} value={usize::from(configuration.months)} on_change={on_months} />
                <RangeField label="Vocabulary identities" min={0} max={4000} step={25} value={configuration.vocabulary_items} on_change={on_vocabulary} />
                <RangeField label="Hanzi identities" min={0} max={4000} step={25} value={configuration.hanzi_items} on_change={on_hanzi} />
                <RangeField label="Radical identities" min={0} max={214} step={1} value={configuration.radical_items} on_change={on_radicals} />
                <RangeField label="Grammar identities" min={0} max={1000} step={5} value={configuration.grammar_items} on_change={on_grammar} />
                <label class="block space-y-2 rounded-xl border border-line bg-raised p-3">
                    <span class="block text-sm font-medium text-ink">{"Deterministic seed"}</span>
                    <input type="number" min="0" value={configuration.seed.to_string()} oninput={on_seed}
                        class="w-full rounded-lg border border-line bg-surface px-3 py-2 text-sm tabular-nums text-ink" />
                </label>
            </div>
            }
            if *active_tab == SimulatorTab::Recognition {
            <div class="space-y-3 rounded-xl border border-line bg-raised p-3">
                <div class="flex flex-wrap items-center justify-between gap-2">
                    <h4 class="text-sm font-semibold text-ink">{"Qualifying recognition days"}</h4>
                    <div class="flex flex-wrap gap-2">
                        {for [
                            ("Early", [55, 20, 10, 6, 4, 3, 2]),
                            ("Balanced", [15, 15, 15, 15, 15, 15, 10]),
                            ("Advanced", [5, 5, 10, 15, 20, 20, 25]),
                        ].into_iter().map(|(name, weights)| {
                            let on_preset = on_preset.clone();
                            let onclick = Callback::from(move |_: MouseEvent| on_preset.emit(weights));
                            html! {
                                <button key={name} type="button" {onclick}
                                    class="rounded-lg border border-line px-3 py-1 text-xs font-semibold text-ink hover:bg-surface">
                                    {name}
                                </button>
                            }
                        })}
                    </div>
                </div>
                <div class="grid gap-2 sm:grid-cols-2 xl:grid-cols-4">
                    {for configuration.stage_weights.iter().enumerate().map(|(index, weight)| {
                        let configuration = configuration.clone();
                        let onchange = Callback::from(move |value: usize| {
                            configuration.set(ScenarioConfiguration {
                                stage_weights: rebalance(configuration.stage_weights, index, value as u8),
                                ..*configuration
                            });
                        });
                        html! {
                            <RangeField key={index} label={format!("Day {} (%)", index + 1)}
                                min={0} max={100} step={1} value={usize::from(*weight)} on_change={onchange} />
                        }
                    })}
                </div>

            </div>
            }
            if *active_tab == SimulatorTab::Activities {
            <div class="grid gap-3 sm:grid-cols-2">
                    <section class="space-y-2" aria-label="Practice exercise weights">
                        <h4 class="text-sm font-medium text-ink">{"Exercises"}</h4>
                        {for EXERCISES.iter().enumerate().map(|(index, exercise)| {
                            let on_weight = on_exercise_weight.clone();
                            let on_change = Callback::from(move |value: usize| on_weight.emit((index, value)));
                            let weight = configuration.activity_distribution.exercises[index];
                            let total: usize = configuration.activity_distribution.exercises.iter().map(|weight| usize::from(*weight)).sum();
                            let percent = usize::from(weight) * 100 / total.max(1);
                            html! {
                                <RangeField key={exercise.slug()}
                                    label={format!("{} ({}%)", exercise.slug(), percent)}
                                    min={0} max={100} step={1} value={usize::from(weight)}
                                    on_change={on_change} />
                            }
                        })}
                    </section>
                    <section class="space-y-2" aria-label="Game weights">
                        <h4 class="text-sm font-medium text-ink">{"Games"}</h4>
                        {for GAMES.iter().enumerate().map(|(index, game)| {
                            let on_weight = on_game_weight.clone();
                            let on_change = Callback::from(move |value: usize| on_weight.emit((index, value)));
                            let weight = configuration.activity_distribution.games[index];
                            let total: usize = configuration.activity_distribution.games.iter().map(|weight| usize::from(*weight)).sum();
                            let percent = usize::from(weight) * 100 / total.max(1);
                            html! {
                                <RangeField key={game.slug()}
                                    label={format!("{} ({}%)", game.title(), percent)}
                                    min={0} max={100} step={1} value={usize::from(weight)}
                                    on_change={on_change} />
                            }
                        })}
                    </section>
            </div>
            }
            </fieldset>
            <div class="flex items-center gap-3">
                if running {
                    <button type="button" onclick={on_stop} disabled={task.state.phase == TaskPhase::Stopping} aria-label="Stop simulation" title="Stop simulation"
                        class="inline-flex size-11 shrink-0 items-center justify-center rounded-lg bg-brand-action text-white focus-visible:outline-2 focus-visible:outline-accent">
                        <Icon data={IconData::LUCIDE_SQUARE} width="20px" height="20px" />
                    </button>
                    <progress max="100" value={task.state.progress.to_string()} aria-label="Simulation progress"
                        class="h-3 w-full accent-accent" />
                    <output class="w-12 shrink-0 text-right text-sm tabular-nums text-ink">{format!("{}%", task.state.progress)}</output>
                } else {
                    <button type="button" onclick={on_generate} aria-label="Run learning simulator" title="Run learning simulator"
                        class="inline-flex size-11 items-center justify-center rounded-lg bg-brand-action text-white focus-visible:outline-2 focus-visible:outline-accent">
                        <Icon data={IconData::LUCIDE_PLAY} width="20px" height="20px" />
                    </button>
                }
            </div>
            if *active_tab == SimulatorTab::Results {
                {match (&task.state.scenario, &task.state.error) {
                    (Some(value), _) => html! {
                        <>
                            <ScenarioReport scenario={value.clone()} />
                            if let Some(audit) = task.state.recording_audit {
                                <div data-simulator-recording-audit="" class="rounded-xl border border-line bg-surface p-3 text-sm text-ink">
                                    <p>{format!("{} Practice records saved", audit.practice_records)}</p>
                                    if audit.has_discrepancies() {
                                        <p role="alert" class="text-red-500">{format!("Recording gap: {} game completions have no personal-data journal", audit.missing_game_events)}</p>
                                    }
                                </div>
                            }
                        </>
                    },
                    (_, Some(error)) => html! { <p role="alert" class="rounded-lg border border-line p-3 text-sm text-red-500">{error}</p> },
                    _ => html! { <p class="text-sm text-muted">{"No simulation results yet."}</p> },
                }}
            } else if let Some(error) = &task.state.error {
                <p role="alert" class="rounded-lg border border-line p-3 text-sm text-red-500">{error}</p>
            }
        </section>
    }
}

#[derive(Properties, PartialEq)]
struct ScenarioReportProps {
    scenario: Rc<Scenario>,
}

#[function_component(ScenarioReport)]
fn scenario_report(props: &ScenarioReportProps) -> Html {
    let value = &props.scenario;
    let practice_sessions = value.sessions.iter().filter(|session| matches!(session.activity, SimulatedActivity::Practice(_))).count();
    html! {
        <div class="space-y-3 rounded-xl border border-line bg-surface p-4" data-simulator-preview="">
            <h4 class="text-sm font-semibold text-ink">{"Simulated history"}</h4>
            <div class="grid grid-cols-2 gap-3 sm:grid-cols-4">
                {for [
                    ("Practice sessions", practice_sessions),
                    ("Game visits", value.game_visits),
                    ("Recognition credits", value.correct_recognitions),
                    ("Incorrect attempts", value.failed_attempts),
                ].into_iter().map(|(label, count)| html! {
                    <div key={label} class="rounded-lg bg-raised p-3">
                        <p class="text-xs text-muted">{label}</p>
                        <p class="mt-1 text-lg font-semibold tabular-nums text-ink">{count}</p>
                    </div>
                })}
            </div>
            <p class="text-xs text-muted">
                {format!("{} to {} UTC. Hanzi stages: {:?}. Word stages: {:?}.",
                    value.earliest.format("%Y-%m-%d"), value.latest.format("%Y-%m-%d"),
                    value.stage_counts, value.word_stage_counts)}
            </p>
            <h5 class="text-sm font-medium text-ink">{"Recent activity samples"}</h5>
            <ul class="space-y-1 text-xs text-muted">
                {for value.sessions.iter().rev().take(10).map(|session| {
                    let label = match &session.activity {
                        SimulatedActivity::Practice(attempts) => format!("Practice: {} attempts", attempts.len()),
                        SimulatedActivity::Game(result) => format!("{}: {}/{} rounds, {}s", result.game.title(), result.correct_rounds, result.rounds, result.elapsed_seconds),
                    };
                    html! {
                        <li class="flex justify-between gap-3 border-b border-line py-1">
                            <span>{label}</span>
                            <time class="shrink-0 tabular-nums">{session.completed_at.format("%Y-%m-%d %H:%M UTC").to_string()}</time>
                        </li>
                    }
                })}
            </ul>
            <p class="text-xs text-muted">
                {"Saved Practice history is replaced on every run. Recognition identities are still synthetic, and games remain timeline-only until their separate event ledger is implemented. This history is not verified mastery."}
            </p>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sliders_always_preserve_one_hundred_percent() {
        for index in 0..7 {
            for value in 0..=100 {
                let weights = rebalance([15, 15, 15, 15, 15, 15, 10], index, value);
                assert_eq!(weights.iter().map(|weight| usize::from(*weight)).sum::<usize>(), 100);
                assert_eq!(usize::from(weights[index]), value);
            }
        }
    }
}
