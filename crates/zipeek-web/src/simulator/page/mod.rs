use crate::shared::ui::*;
use crate::shared::ui::ConfirmationIntent;
use crate::shared::ui::*;
use web_sys::HtmlInputElement;
use zipeek_exercises::definition::exercise_title;
use zipeek_ui::button::Button;
use zipeek_ui::input::TextField;
use zipeek_ui::layout::*;
use zipeek_ui::navigation::Segment;
use zipeek_ui::typography::Typography;

mod draft;
mod range_field;
mod recognition_distribution;
mod results;
mod run_log;
mod setup;
mod toolbar;

use draft::{DraftAction, SimulatorDraft};
use range_field::{RangeField, RangeFieldIcon};
use recognition_distribution::RecognitionDistribution;
pub use results::{ExecutionReport, report_state_icon, report_stop_action};
use toolbar::{SimulatorTab, SimulatorToolbar};
use yew::prelude::*;
use yew_icons::{Icon, IconData};

use crate::simulator::task::TaskPhase;
use crate::simulator::task::*;
use zipeek_simulator::*;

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
    let draft = use_reducer_eq(SimulatorDraft::default);
    let configuration = draft.configuration;
    let exercise_group = use_state(|| ExerciseGroup::Vocabulary);
    let active_tab = use_state(|| SimulatorTab::Targets);
    let drawer = use_state(SimulatorDrawer::default);
    let specification = draft.specification();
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

    let on_edit = {
        let dispatcher = draft.dispatcher();
        Callback::from(move |action: DraftAction| dispatcher.dispatch(action))
    };
    let on_tab = {
        let active_tab = active_tab.clone();
        Callback::from(move |tab: SimulatorTab| active_tab.set(tab))
    };
    let on_months = on_edit.reform(DraftAction::Months);
    let on_vocabulary = on_edit.reform(DraftAction::Vocabulary);
    let on_hanzi = on_edit.reform(DraftAction::Hanzi);
    let on_radicals = on_edit.reform(DraftAction::Radicals);
    let on_grammar = on_edit.reform(DraftAction::Grammar);
    let on_session_spacing = on_edit.reform(DraftAction::SessionSpacing);
    let on_practice_duration = on_edit.reform(DraftAction::PracticeDuration);
    let on_revisit_min = on_edit.reform(DraftAction::RevisitMin);
    let on_revisit_max = on_edit.reform(DraftAction::RevisitMax);
    let on_small_preset = on_edit.reform(|_: MouseEvent| DraftAction::SmallScenario);
    let on_seed = {
        let on_edit = on_edit.clone();
        Callback::from(move |event: InputEvent| {
            if let Some(input) = event.target_dyn_into::<HtmlInputElement>() {
                on_edit.emit(DraftAction::Seed(input.value()));
            }
        })
    };
    let on_end_date = {
        let on_edit = on_edit.clone();
        Callback::from(move |event: Event| {
            if let Some(input) = event.target_dyn_into::<HtmlInputElement>() {
                on_edit.emit(DraftAction::EndDate(input.value()));
            }
        })
    };
    let on_preset = on_edit.reform(DraftAction::RecognitionPreset);
    let on_recognition_weight =
        on_edit.reform(|(index, value)| DraftAction::RecognitionWeight(index, value));
    let on_exercise_weight =
        on_edit.reform(|(index, value)| DraftAction::ExerciseWeight(index, value));
    let on_game_weight = on_edit.reform(|(index, value)| DraftAction::GameWeight(index, value));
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
            .unwrap_or(configuration)
    });
    let on_stop = {
        let task = task.clone();
        Callback::from(move |_: MouseEvent| task.stop())
    };

    html! {
        <section
            data-learning-simulator=""
            class="min-w-0 space-y-3"
        >
            <SimulatorToolbar
                active_tab={*active_tab}
                on_tab={on_tab}
                phase={task.state.phase}
                stage={task.state.stage}
                progress={task.state.progress}
                can_start={validation_error.is_none()}
                on_report={open_execution}
                on_stop={on_stop.clone()}
                {on_preview}
                on_run={confirm_run}
            />
            if let Some(error) = &validation_error {
                <p
                    id="simulator-validation"
                    role="alert"
                    class={Typography::BodyMuted.class()}
                >
                    {error}
                </p>
            }
            <fieldset
                disabled={running}
                class="space-y-3 disabled:opacity-50"
            >
            if *active_tab == SimulatorTab::Targets {
            <Button
                on_click={on_small_preset}
                class="rounded-lg border border-line px-3 py-2 text-sm hover:bg-raised"
            >
                {"Small scenario"}
            </Button>
            <div class={GridStyle::WideCatalogue.class()}>
                <RangeField
                    label="Months of history"
                    icon={RangeFieldIcon::History}
                    field_id="months"
                    min={1}
                    max={6}
                    step={1}
                    value={usize::from(configuration.months)}
                    on_change={on_months}
                />
                <RangeField
                    label="Vocabulary"
                    icon={RangeFieldIcon::Vocabulary}
                    field_id="vocabulary"
                    min={0}
                    max={4000}
                    step={25}
                    value={configuration.vocabulary_items}
                    on_change={on_vocabulary}
                />
                <RangeField
                    label="Hanzi"
                    icon={RangeFieldIcon::Hanzi}
                    field_id="hanzi"
                    min={0}
                    max={4000}
                    step={25}
                    value={configuration.hanzi_items}
                    on_change={on_hanzi}
                />
                <RangeField
                    label="Radicals"
                    icon={RangeFieldIcon::Radical}
                    field_id="radicals"
                    min={0}
                    max={214}
                    step={1}
                    value={configuration.radical_items}
                    on_change={on_radicals}
                />
                <RangeField
                    label="Grammar"
                    icon={RangeFieldIcon::Grammar}
                    field_id="grammar"
                    min={0}
                    max={1000}
                    step={5}
                    value={configuration.grammar_items}
                    on_change={on_grammar}
                />
                <label class="block space-y-1 p-2">
                    <span class="inline-flex items-center gap-2 text-sm font-medium text-ink">
                        <Icon
                            data={IconData::LUCIDE_SLIDERS_HORIZONTAL}
                            width="16px"
                            height="16px"
                        />
                        {"Reproducibility seed"}
                    </span>
                    <TextField
                        inputmode="numeric"
                        value={draft.seed_text.clone()}
                        on_input={on_seed}
                        described_by={validation_error.as_ref().map(|_| "simulator-validation")}
                        class="w-full rounded-lg border border-line bg-surface px-3 py-2 text-sm tabular-nums text-ink"
                    />
                </label>
                <label class="block space-y-1 p-2">
                    <span class="text-sm font-medium">{"History end date (UTC)"}</span>
                    <input
                        type="date"
                        aria-label="Simulation history end date"
                        value={draft.end_date.clone()}
                        onchange={on_end_date}
                        class="w-full rounded-lg border border-line bg-surface px-3 py-2 text-sm text-ink"
                    />
                    <span class="block text-xs text-muted">
                        {"The seed, end date and all settings reproduce the same generated scenario."}
                    </span>
                </label>
            </div>
            }
            if *active_tab == SimulatorTab::Timing {
                <section
                    class="space-y-4"
                    aria-label="Simulation timing"
                >
                    <div class="rounded-lg border border-line p-3 space-y-2">
                        <h4 class="text-sm font-semibold text-ink">
                            {"Virtual daily schedule"}
                        </h4>
                        <p class={Typography::Caption.class()}>
                            {"Controls the nominal gap between the three recognition practice slots. The first slot is anchored at 08:00 UTC, with the existing completion-time minute offsets. These are historical timestamps, not real waits."}
                        </p>
                        <RangeField
                            label="Session spacing (hours)"
                            icon={RangeFieldIcon::History}
                            field_id="session-spacing"
                            min={2}
                            max={6}
                            step={1}
                            value={usize::from(configuration.session_spacing_hours)}
                            on_change={on_session_spacing}
                        />
                        <RangeField
                            label="Practice duration (minutes)"
                            icon={RangeFieldIcon::History}
                            field_id="practice-duration"
                            min={0}
                            max={60}
                            step={5}
                            value={usize::from(configuration.practice_duration_minutes)}
                            on_change={on_practice_duration}
                        />
                    </div>
                    <div class="rounded-lg border border-line p-3 space-y-2">
                        <h4 class="text-sm font-semibold text-ink">
                            {"Repeated-practice revision"}
                        </h4>
                        <p class={Typography::Caption.class()}>
                            {"These bounds control when an individual item returns in the repeated-practice schedule. Changing one bound adjusts the other if necessary."}
                        </p>
                        <div class={GridStyle::CompactTwoColumns.class()}>
                            <RangeField
                                label="Minimum interval (days)"
                                icon={RangeFieldIcon::History}
                                field_id="revisit-min"
                                min={1}
                                max={14}
                                step={1}
                                value={usize::from(configuration.revisit_min_days)}
                                on_change={on_revisit_min}
                            />
                            <RangeField
                                label="Maximum interval (days)"
                                icon={RangeFieldIcon::History}
                                field_id="revisit-max"
                                min={1}
                                max={14}
                                step={1}
                                value={usize::from(configuration.revisit_max_days)}
                                on_change={on_revisit_max}
                            />
                        </div>
                    </div>
                    <div class="rounded-lg border border-line p-3 space-y-1 text-sm">
                        <h4 class="font-semibold text-ink">
                            {"Recognition qualification"}
                        </h4>
                        <p class="text-muted">
                            {"24 simulated hours between qualifying days. The scoring policy is unchanged; no wall-clock cooldown is imposed."}
                        </p>
                    </div>
                </section>
            }
            if *active_tab == SimulatorTab::Learning {
                <p class={Typography::Caption.class()}>
                    {"Repeated learning is included in every UI simulation. Recognition targets remain prescribed; synthetic Knowledge Points are preview-only."}
                </p>
                <RecognitionDistribution
                    weights={configuration.stage_weights}
                    on_change={on_recognition_weight}
                    on_preset={on_preset.clone()}
                />
            }
            if *active_tab == SimulatorTab::Exercises {
                    <nav
                        aria-label="Exercise categories"
                        class={FlowStyle::WrappingRow.class()}
                    >
                        {for ExerciseGroup::ALL.into_iter().map(|group| {
                            let selected = *exercise_group == group;
                            let exercise_group = exercise_group.clone();
                            let onclick = Callback::from(move |_: MouseEvent| exercise_group.set(group));
                            html! { <Segment on_select={onclick} selected={selected} class={classes!("rounded-lg", "border", "px-3", "py-2", "text-sm", if selected { classes!("border-accent", "bg-raised") } else { classes!("border-line", "text-muted") })}><>{group.title()}</></Segment> }
                        })}
                    </nav>
                    <section
                        class={GridStyle::CompactTwoColumns.class()}
                        aria-label="Practice exercise weights"
                    >
                        <p class="col-span-full text-xs text-muted">
                            {"Relative frequency of each exercise. Zero excludes it from selection."}
                        </p>
                        {for EXERCISES.iter().enumerate().filter(|(_, exercise)| exercise_group.includes(exercise.slug())).map(|(index, exercise)| {
                            let on_weight = on_exercise_weight.clone();
                            let on_change = Callback::from(move |value: usize| on_weight.emit((index, value)));
                            let weight = configuration.activity_distribution.exercises[index];
                            html! {
                                <RangeField
                                    key={exercise.slug()}
                                    label={exercise_title(exercise.slug())}
                                    icon={RangeFieldIcon::Exercise}
                                    field_id={exercise.slug()}
                                    min={0}
                                    max={100}
                                    step={1}
                                    value={usize::from(weight)}
                                    compact={true}
                                    on_change={on_change}
                                />
                            }
                        })}
                    </section>
            }
            if *active_tab == SimulatorTab::Games {
                    <section
                        class={GridStyle::CompactTwoColumns.class()}
                        aria-label="Game weights"
                    >
                        <p class="col-span-full text-xs text-muted">
                            {"Relative frequency of each game. Zero excludes it from selection."}
                        </p>
                        {for GAMES.iter().enumerate().map(|(index, game)| {
                            let on_weight = on_game_weight.clone();
                            let on_change = Callback::from(move |value: usize| on_weight.emit((index, value)));
                            let weight = configuration.activity_distribution.games[index];
                            html! {
                                <RangeField
                                    key={game.slug()}
                                    label={game.title()}
                                    icon={RangeFieldIcon::Game}
                                    field_id={game.slug()}
                                    min={0}
                                    max={100}
                                    step={1}
                                    value={usize::from(weight)}
                                    compact={true}
                                    on_change={on_change}
                                />
                            }
                        })}
                    </section>
            }
            </fieldset>
            {match *drawer {
                SimulatorDrawer::Closed => Html::default(),
                SimulatorDrawer::Execution => html! {
                    <Drawer
                        key="execution"
                        title="Execution report"
                        width={DrawerWidth::Wide}
                        on_close={on_close.clone()}
                        scroll={DrawerScroll::Content}
                        title_suffix={report_state_icon(&task.state)}
                        header_actions={report_stop_action(&task.state, on_stop.clone())}
                    >
                        <ExecutionReport
                            configuration={run_configuration}
                            task={task.state.clone()}
                        />
                    </Drawer>
                },
                SimulatorDrawer::ConfirmRun => html! {
                    <ConfirmationDialog intent={ConfirmationIntent::Destructive} title="Replace learning history?"
                        description="Existing learning history will be erased after preflight and generation succeed."
                        confirm_label="Start simulation" action_presentation={ConfirmationActionPresentation::Icons} wide=true icon={IconData::LUCIDE_GAMEPAD_2} confirm_icon={IconData::LUCIDE_GAMEPAD_2}
                        on_confirm={on_generate} on_cancel={on_close} confirm_test_id={Some(AttrValue::from("simulator-run"))}>
                        <div
                            data-simulator-confirm-summary=""
                            class="grid grid-cols-2 gap-2 sm:grid-cols-3"
                        >
                            {for [
                                (IconData::LUCIDE_CLOCK, format!("{} {}", configuration.months, if configuration.months == 1 { "month" } else { "months" })),
                                (IconData::LUCIDE_BOOK_OPEN, format!("{} vocabulary", configuration.vocabulary_items)),
                                (IconData::LUCIDE_PENCIL, format!("{} Hanzi", configuration.hanzi_items)),
                                (IconData::LUCIDE_PUZZLE, format!("{} radicals", configuration.radical_items)),
                                (IconData::LUCIDE_GRADUATION_CAP, format!("{} grammar", configuration.grammar_items)),
                            ].into_iter().map(|(icon, label)| html! {
                                <div class="flex min-w-0 items-center gap-2 rounded-lg border border-line bg-raised px-3 py-2 text-sm text-ink">
                                    <Icon
                                        data={icon}
                                        width="18px"
                                        height="18px"
                                        class="shrink-0 text-accent"
                                    />
                                    <span class="min-w-0 break-words">{label}</span>
                                </div>
                            })}
                        </div>
                        <p class="flex items-start gap-2 border-t border-line pt-3 text-sm text-muted">
                            <Icon
                                data={IconData::LUCIDE_ALERT_TRIANGLE}
                                width="18px"
                                height="18px"
                                class="mt-0.5 shrink-0 text-accent"
                            />
                            {"Stopping or failure after replacement begins may leave partial data."}
                        </p>
                    </ConfirmationDialog>
                },
            }}
        </section>
    }
}
