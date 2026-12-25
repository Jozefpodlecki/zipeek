use super::super::CONTROL;
use super::detail_loader::DetailLoadState;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_application::statistics::HistoryEntry;
use zipeek_exercises::definition::exercise_title;
use zipeek_games::icon_pairs::all_words;
use zipeek_pedagogy::learning::assessment::*;
use zipeek_pedagogy::learning::games::*;
use zipeek_pedagogy::learning::recorded_games::*;
use zipeek_pedagogy::learning::*;
use zipeek_ui::button::Button;
use zipeek_ui::progress::*;
use zipeek_ui::typography::Typography;

const ATTEMPTS_PER_PAGE: usize = 20;

#[derive(Properties, PartialEq)]
pub struct HistoryDetailsProps {
    pub entry: HistoryEntry,
    pub detail: DetailLoadState,
}

#[function_component(HistoryDetails)]
pub fn history_details(props: &HistoryDetailsProps) -> Html {
    let technical_open = use_state_eq(|| false);
    let page = use_state_eq(|| 0usize);
    let event = match &props.detail {
        DetailLoadState::Ready(event) => event,
        DetailLoadState::Loading => {
            return html! {
                <div
                    class="my-3 rounded-xl bg-raised p-3 text-sm text-muted"
                    role="status"
                    data-history-detail-loading=""
                >
                    {"Loading saved evidence…"}
                </div>
            };
        }
        DetailLoadState::Failed(error) => {
            return html! {
                <div
                    class="my-3 rounded-xl bg-raised p-3 text-sm"
                    role="alert"
                    data-history-evidence-error=""
                >
                    <p class="font-medium">
                        {"This record could not be read"}
                    </p>
                    <p class="mt-1 break-words text-muted">
                        {error}
                    </p>
                    <p class="mt-1 break-all text-xs text-muted">
                        {&props.entry.id}
                    </p>
                </div>
            };
        }
    };
    let toggle_technical = {
        let open = technical_open.clone();
        Callback::from(move |_: MouseEvent| open.set(!*open))
    };
    let details = match &event.activity {
        LearningEventKind::Practice { attempts } => {
            let page_count = attempts.len().div_ceil(ATTEMPTS_PER_PAGE).max(1);
            let current = (*page).min(page_count - 1);
            html! {
                <>
                    <ul class="divide-y divide-line">
                        {for attempts.iter().skip(current * ATTEMPTS_PER_PAGE).take(ATTEMPTS_PER_PAGE).map(|attempt| html! {
                            <li
                                key={attempt.id.0.clone()}
                                class="flex flex-wrap justify-between gap-3 py-2 text-sm"
                            >
                                <span>
                                    {exercise_title(&attempt.exercise_id)}
                                </span>
                                <span class="text-muted">
                                    {outcome_label(&attempt.outcome)}
                                </span>
                                if let ExerciseOutcome::Assessed(assessment) = &attempt.outcome {
                                    {for assessment.item_evidence.iter().filter(|evidence| evidence.capability == AssessmentCapability::LexicalCombination).map(|evidence| html! {
                                        <div
                                            class="w-full space-y-1"
                                            data-history-phrase=""
                                        >
                                            <p
                                                lang="zh-Hans"
                                                class="text-lg font-medium"
                                            >
                                                {&evidence.target}
                                            </p>
                                            <p class={Typography::Caption.class()}>
                                                {format!("{} · {} hints", if evidence.assisted { "Assisted" } else { "Independent" }, evidence.hints)}
                                            </p>
                                        </div>
                                    })}
                                }
                            </li>
                        })}
                    </ul>
                    if page_count > 1 {
                        <nav
                            class="flex items-center justify-end gap-2"
                            aria-label="Attempt details pages"
                        >
                            <Button
                                class={CONTROL}
                                disabled={current == 0}
                                label="Previous attempts"
                                title="Previous attempts"
                                on_click={{
                                let page = page.clone(); Callback::from(move |_: MouseEvent| page.set(current.saturating_sub(1)))
                            }}
                            ><Icon data={IconData::LUCIDE_CHEVRON_LEFT} width="16px" /></Button>
                            <span class="text-xs tabular-nums text-muted">
                                {format!("{} / {page_count}", current + 1)}
                            </span>
                            <Button
                                class={CONTROL}
                                disabled={current + 1 >= page_count}
                                label="Next attempts"
                                title="Next attempts"
                                on_click={{
                                let page = page.clone(); Callback::from(move |_: MouseEvent| page.set(current + 1))
                            }}
                            ><Icon data={IconData::LUCIDE_CHEVRON_RIGHT} width="16px" /></Button>
                        </nav>
                    }
                </>
            }
        }
        LearningEventKind::Game(result) => html! {
            <>
                <p class={Typography::Caption.class()}>
                    {game_session_label(result)}
                </p>
                {game_details(result)}
            </>
        },
        LearningEventKind::StudySet(set) => {
            html! { <p class="text-sm">{format!("{} acquired with {} items.", set.title, set.items.len())}</p> }
        }
    };
    html! {
        <div
            class="my-3 space-y-3 rounded-xl bg-raised p-3"
            data-history-details=""
        >
            if event.source == RecordingSource::Simulator {
                <p class={Typography::Caption.class()}>
                    {"Synthetic evidence generated by the learning simulator."}
                </p>
            }
            if let Some(context) = &event.context {
                <p class={Typography::BodyMuted.class()}>
                    {context}
                </p>
            }
            {details}
            <Button
                class="inline-flex items-center gap-2 rounded-lg text-xs text-muted hover:text-ink focus-visible:outline-2 focus-visible:outline-accent"
                on_click={toggle_technical}
                expanded={technical_open.to_string()}
            >
                <Icon
                    data={IconData::LUCIDE_FILE_TEXT}
                    width="16px"
                />
                {"Inspect saved evidence"}
            </Button>
            if *technical_open {
                <pre
                    class="max-h-64 overflow-auto whitespace-pre-wrap break-words text-xs text-muted"
                    data-history-technical=""
                >
                    {serde_json::to_string_pretty(event.as_ref()).unwrap_or_else(|error| format!("Evidence could not be displayed: {error}"))}
                </pre>
            }
        </div>
    }
}

fn icon_pairs(result: &GameResult) -> Option<&[IconPairObservation]> {
    let GameResult::Recorded(recorded) = result else {
        return None;
    };
    match &recorded.details {
        RecordedGameDetails::IconPairsObservations { pairs }
        | RecordedGameDetails::SimulatedIconPairsObservations { pairs } => Some(pairs),
        _ => None,
    }
}

fn game_session_label(result: &GameResult) -> String {
    let summary = result.summary();
    let status = if summary.completed {
        "Completed"
    } else {
        "Incomplete"
    };
    match summary.elapsed_seconds {
        Some(seconds) => format!("{status} · {}m {:02}s", seconds / 60, seconds % 60),
        None => status.to_owned(),
    }
}

fn synthetic_outcomes(result: &GameResult) -> Vec<&RoundOutcome> {
    match result {
        GameResult::Recorded(_) => Vec::new(),
        GameResult::IconPairs(recorded) => {
            recorded.rounds.iter().map(|round| &round.outcome).collect()
        }
        GameResult::ProvinceQuest(recorded) => {
            recorded.rounds.iter().map(|round| &round.outcome).collect()
        }
        GameResult::TimeWeaver(recorded) => {
            recorded.rounds.iter().map(|round| &round.outcome).collect()
        }
        GameResult::ToneDetective(recorded) => {
            recorded.rounds.iter().map(|round| &round.outcome).collect()
        }
        GameResult::CloudMatch(recorded) => {
            recorded.rounds.iter().map(|round| &round.outcome).collect()
        }
        GameResult::Crosswords(recorded) => {
            recorded.rounds.iter().map(|round| &round.outcome).collect()
        }
        GameResult::ClassifierMarket(recorded) => {
            recorded.rounds.iter().map(|round| &round.outcome).collect()
        }
        GameResult::ListeningNavigator(recorded) => {
            recorded.rounds.iter().map(|round| &round.outcome).collect()
        }
        GameResult::SentenceRelay(recorded) => {
            recorded.rounds.iter().map(|round| &round.outcome).collect()
        }
        GameResult::MarketBargain(recorded) => {
            recorded.rounds.iter().map(|round| &round.outcome).collect()
        }
        GameResult::RadicalForge(recorded) => {
            recorded.rounds.iter().map(|round| &round.outcome).collect()
        }
        GameResult::DialogueQuest(recorded) => {
            recorded.rounds.iter().map(|round| &round.outcome).collect()
        }
    }
}

#[derive(Properties, PartialEq)]
struct SyntheticOutcomesProps {
    outcomes: Vec<RoundOutcome>,
}

#[function_component(SyntheticOutcomes)]
fn synthetic_outcomes_view(props: &SyntheticOutcomesProps) -> Html {
    let page = use_state_eq(|| 0usize);
    let page_count = props.outcomes.len().div_ceil(ATTEMPTS_PER_PAGE).max(1);
    let current = (*page).min(page_count - 1);
    let start = current * ATTEMPTS_PER_PAGE;
    let visible = &props.outcomes[start..(start + ATTEMPTS_PER_PAGE).min(props.outcomes.len())];
    let segments = visible
        .iter()
        .map(|outcome| {
            if !outcome.correct {
                SegmentState::Failed
            } else if outcome.hints_used > 0 {
                SegmentState::Assisted
            } else {
                SegmentState::Matched
            }
        })
        .collect::<Vec<_>>();
    html! {
        <div
            class="space-y-2"
            data-history-synthetic-rounds=""
        >
            <p class={Typography::Caption.class()}>
                {"Synthetic rounds; numerical prompt identities are not vocabulary evidence."}
            </p>
            if !segments.is_empty() {
                <OutcomeProgress
                    {segments}
                    label="Visible synthetic round outcomes"
                    item_label="Pair"
                />
            }
            <ul class="divide-y divide-line">
                {for visible.iter().enumerate().map(|(index, outcome)| {
                    let label = if !outcome.correct { "Failed" } else if outcome.hints_used > 0 { "Assisted" } else { "Correct" };
                    html! {
                        <li class="flex flex-wrap justify-between gap-2 py-2 text-sm">
                            <span>
                                {format!("Round {} · {label}", start + index + 1)}
                            </span>
                            <span class={Typography::Caption.class()}>
                                {format!("{} mistakes · {} hints · {}s", outcome.failed_attempts, outcome.hints_used, outcome.elapsed_seconds)}
                            </span>
                        </li>
                    }
                })}
            </ul>
            if page_count > 1 {
                <nav
                    class="flex items-center justify-end gap-2"
                    aria-label="Synthetic round pages"
                >
                    <Button
                        class={CONTROL}
                        label="Previous rounds"
                        disabled={current == 0}
                        on_click={{
                        let page = page.clone();
                        Callback::from(move |_: MouseEvent| page.set(current.saturating_sub(1)))
                    }}
                    ><Icon data={IconData::LUCIDE_CHEVRON_LEFT} width="16px" /></Button>
                    <span class="text-xs tabular-nums">
                        {format!("{} / {page_count}", current + 1)}
                    </span>
                    <Button
                        class={CONTROL}
                        label="Next rounds"
                        disabled={current + 1 >= page_count}
                        on_click={{
                        let page = page.clone();
                        Callback::from(move |_: MouseEvent| page.set(current + 1))
                    }}
                    ><Icon data={IconData::LUCIDE_CHEVRON_RIGHT} width="16px" /></Button>
                </nav>
            }
        </div>
    }
}

fn game_details(result: &GameResult) -> Html {
    if let Some(pairs) = icon_pairs(result) {
        let catalogue = all_words();
        let segments = pairs
            .iter()
            .map(|pair| match pair.outcome {
                IconPairOutcome::Matched => SegmentState::Matched,
                IconPairOutcome::Assisted => SegmentState::Assisted,
                IconPairOutcome::Failed => SegmentState::Failed,
            })
            .collect::<Vec<_>>();
        return html! {
            <div
                class="space-y-3"
                data-history-icon-pairs=""
            >
                <OutcomeProgress
                    {segments}
                    label="Recorded pair outcomes"
                    item_label="Pair"
                />
                <ul class="divide-y divide-line">
                    {for pairs.iter().map(|pair| {
                        let (label, icon) = match pair.outcome {
                            IconPairOutcome::Matched => ("Matched", IconData::LUCIDE_CHECK),
                            IconPairOutcome::Assisted => ("Assisted", IconData::LUCIDE_LIGHTBULB),
                            IconPairOutcome::Failed => ("Failed", IconData::LUCIDE_X),
                        };
                        let association = catalogue.iter().find(|word| word.icon_key == pair.icon_key && word.hanzi == pair.hanzi && word.pinyin == pair.pinyin);
                        html! {
                            <li
                                key={format!("{}:{}", pair.icon_key, pair.hanzi)}
                                class="flex flex-wrap items-center gap-3 py-2 text-sm"
                            >
                                if let Some(word) = association {
                                    <Icon
                                        data={word.icon}
                                        width="24px"
                                        height="24px"
                                    />
                                }
                                <div class="min-w-0 flex-1">
                                    <span class="font-medium">
                                        {&pair.hanzi}
                                    </span>
                                    <span class="ml-2 text-xs text-muted">
                                        {&pair.pinyin}
                                    </span>
                                    <p class="mt-1 text-xs text-muted">
                                        {format!("{} mistakes", pair.mistakes)}
                                    </p>
                                </div>
                                <span
                                    class="inline-flex items-center gap-1 text-xs"
                                    title={label}
                                >
                                    <Icon
                                        data={icon}
                                        width="16px"
                                        height="16px"
                                    />
                                    {label}
                                </span>
                            </li>
                        }
                    })}
                </ul>
                <p class={Typography::Caption.class()}>
                    {"Pair outcomes are game evidence, not recognition or mastery credits."}
                </p>
            </div>
        };
    }
    if !matches!(result, GameResult::Recorded(_)) {
        let outcomes = synthetic_outcomes(result)
            .into_iter()
            .cloned()
            .collect::<Vec<_>>();
        return html! { <SyntheticOutcomes {outcomes} /> };
    }
    let detail = if let GameResult::Recorded(recorded) = result {
        match &recorded.details {
            RecordedGameDetails::IconPairs {
                words,
                pair_attempts,
                ..
            } => format!(
                "{pair_attempts} attempts · {}",
                words
                    .iter()
                    .take(24)
                    .cloned()
                    .collect::<Vec<_>>()
                    .join("、")
            ),
            RecordedGameDetails::CloudMatch {
                best_combo,
                timed_out_waves,
                ..
            } => format!("Best combo: {best_combo} · Timed-out waves: {timed_out_waves}"),
            RecordedGameDetails::ProvinceQuest { region_ids, .. } => format!(
                "Recorded regions: {}",
                region_ids
                    .iter()
                    .take(24)
                    .cloned()
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            RecordedGameDetails::TimeWeaver { mode, .. } => format!("Mode: {mode}"),
            RecordedGameDetails::ToneDetective { missed_tones, .. } => format!(
                "Missed tones: {}",
                missed_tones
                    .iter()
                    .take(24)
                    .map(|(syllable, tone)| format!("{syllable} {tone}"))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            RecordedGameDetails::MarketBargain {
                mistakes,
                difficulty,
                support,
                ..
            } => format!("{difficulty} · {support} · {mistakes} mistakes"),
            RecordedGameDetails::Crosswords { words, .. } => format!(
                "Recorded words: {}",
                words
                    .iter()
                    .take(24)
                    .cloned()
                    .collect::<Vec<_>>()
                    .join("、")
            ),
            RecordedGameDetails::ClassifierMarket {
                question_indices, ..
            } => format!(
                "Question indices: {:?}",
                question_indices.iter().take(24).collect::<Vec<_>>()
            ),
            RecordedGameDetails::ListeningNavigator { final_position, .. } => format!(
                "Final position: ({}, {})",
                final_position.0, final_position.1
            ),
            RecordedGameDetails::SentenceRelay { sentences, .. } => sentences
                .iter()
                .take(24)
                .cloned()
                .collect::<Vec<_>>()
                .join(" · "),
            RecordedGameDetails::RadicalForge { characters, .. } => characters
                .iter()
                .take(24)
                .cloned()
                .collect::<Vec<_>>()
                .join("、"),
            RecordedGameDetails::DialogueQuest { prompts, .. } => prompts
                .iter()
                .take(24)
                .cloned()
                .collect::<Vec<_>>()
                .join(" · "),
            RecordedGameDetails::IconPairsObservations { .. }
            | RecordedGameDetails::SimulatedIconPairsObservations { .. } => String::new(),
        }
    } else {
        "See saved evidence for simulated round details.".into()
    };
    html! {
        <div class="space-y-2 text-sm">
            <p>
                {detail}
            </p>
            <p class={Typography::Caption.class()}>
                {"Game outcomes do not establish item recognition."}
            </p>
        </div>
    }
}

fn outcome_label(outcome: &ExerciseOutcome) -> String {
    match outcome {
        ExerciseOutcome::Completed => "Completed without a score".into(),
        ExerciseOutcome::Skipped => "Skipped".into(),
        ExerciseOutcome::Scored { earned, possible } => format!("{earned} / {possible}"),
        ExerciseOutcome::Assessed(assessment) => format!(
            "{:?} · {} attempts · {} mistakes",
            assessment.verdict, assessment.attempts, assessment.mistakes
        ),
    }
}
