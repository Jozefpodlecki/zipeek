use super::super::grammar_catalogue::GrammarCatalogueExplorer;
use super::CONTROL;
use super::{
    CARD,
    charts::{ActivityChart, RecognitionSummary},
    explorers::{EvidenceTable, RecognitionTable},
    history::{HistoryExplorer, HistoryView},
    loader::CalendarLoadState,
    state::{DashboardState, DashboardTab, EvidenceView},
};
use crate::app::{Route, use_required_navigator};
use crate::settings::use_preferences_service;
use crate::statistics::{AnalysisState, TargetSelector, use_pedagogy_analysis};
use crate::word_sets::MIN_PRACTICE_WORDS;
use chrono::NaiveDate;
use std::collections::HashMap;
use std::rc::Rc;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_application::statistics::SectionPayload;
use zipeek_exercises::definition::exercise_title;
use zipeek_ui::button::{Button, IconButton};
use zipeek_ui::layout::DisclosurePanel;
use zipeek_ui::typography::Typography;

#[derive(Properties, PartialEq)]
pub struct SectionProps {
    pub query: DashboardState,
    pub data: Rc<SectionPayload>,
    pub on_section: Callback<DashboardTab>,
    pub history_view: HistoryView,
    pub on_history_view: Callback<HistoryView>,
    pub on_history_day: Callback<Option<NaiveDate>>,
    pub calendar: CalendarLoadState,
    pub learning_revision: u64,
    pub busy: bool,
}

#[function_component(StatisticsSection)]
pub fn statistics_section(props: &SectionProps) -> Html {
    let data = &props.data;
    let review_focus = use_preferences_service().read().review_focus;
    let analysis = use_pedagogy_analysis();
    let review_count = match &analysis.state {
        AnalysisState::Ready(value) => value.review_word_ids().count(),
        _ => 0,
    };
    let navigator = use_required_navigator();
    let start_review = Callback::from(move |_: MouseEvent| {
        if let Err(error) = navigator.push_with_query(
            &Route::PracticeSetup,
            &HashMap::from([("source", "recall-review")]),
        ) {
            log::warn!("Could not open recall review: {error}");
        }
    });
    let section = match props.query.tab {
        DashboardTab::Overview => html! { <>
            <div class="grid grid-cols-2 gap-3 lg:grid-cols-4">{for [
                (IconData::LUCIDE_BOOK_OPEN, "Recognized words · lifetime", data.recognition.vocabulary.stages[7].items.to_string()), (IconData::LUCIDE_SCAN_LINE, "Recognized Hanzi · lifetime", data.recognition.hanzi.stages[7].items.to_string()),
                (IconData::LUCIDE_CLOCK, "Active days", data.overview.active_days.to_string()), (IconData::LUCIDE_CHECK, "Assessed accuracy", if data.overview.assessed == 0 { "—".into() } else { format!("{:.0}%", data.overview.correct as f64 * 100.0 / data.overview.assessed as f64) }),
             ].map(|(icon, label, value)| html! {
                 <div class={CARD}>
                     <div class="flex items-center justify-between gap-2">
                         <p class="text-xs font-medium text-muted">
                             {label}
                         </p>
                         <Icon
                             data={icon}
                             width="18px"
                             height="18px"
                             class="shrink-0 text-accent"
                         />
                     </div>
                     <p class="mt-2 text-3xl font-semibold tabular-nums tracking-tight">
                         {value}
                     </p>
                 </div>
             })}</div>
            <section class={CARD}>
                <TargetSelector />
            </section>
            <div class="grid items-start gap-4 2xl:grid-cols-2">
                <ActivityChart timeline={data.activity.clone()} />
                <RecognitionSummary distribution={data.recognition.clone()} />
            </div>
            <section class={classes!(CARD, "flex", "items-center", "gap-3")}>
                <div class="min-w-0 flex-1">
                    <h2 class={Typography::Heading.class()}>
                        {"Recall review"}
                    </h2>
                    <p class={Typography::BodyMuted.class()}>
                        {if review_count > 0 { format!("{review_count} words with unresolved recall mistakes") } else { "Inspect available review evidence.".into() }}
                    </p>
                </div>
                if review_count >= MIN_PRACTICE_WORDS {
                    <IconButton
                        on_click={start_review.clone()}
                        title="Start recall review"
                        label="Start recall review"
                        class="grid size-10 place-items-center rounded-lg bg-brand-action text-white"
                        icon={IconData::LUCIDE_PLAY}
                        width="20px"
                        height="20px"
                    />
                } else {
                    <Button
                        class={CONTROL}
                        on_click={{let callback = props.on_section.clone(); Callback::from(move |_: MouseEvent| callback.emit(DashboardTab::Review))}}
                    >
                        {"Review"}
                    </Button>
                }
            </section>
        </> },
        DashboardTab::Activity => {
            html! {
                <>
                    <ActivityChart timeline={data.activity.clone()} />
                    <section class={CARD}>
                        <h2 class={Typography::Heading.class()}>
                            {"Exercise activity"}
                        </h2>
                        <div class="mt-3 divide-y divide-line">
                            {for data.exercises.iter().map(|row| html! {
                                <div
                                    key={row.name.clone()}
                                    class="flex flex-wrap justify-between gap-2 py-3 text-sm"
                                >
                                    <span>
                                        {exercise_title(&row.name)}
                                    </span>
                                    <span class={Typography::Caption.class()}>
                                        {format!("{} attempts ? {} assessed ? {} correct",row.attempts,row.assessed,row.correct)}
                                    </span>
                                </div>
                            })}
                        </div>
                    </section>
                </>
            }
        }
        DashboardTab::Vocabulary
        | DashboardTab::Characters
        | DashboardTab::Grammar
        | DashboardTab::Review => {
            let review = props.query.tab == DashboardTab::Review;
            let enabled = !review
                || if props.query.view == EvidenceView::Recognition {
                    review_focus.includes_recognition()
                } else {
                    review_focus.includes_practice()
                };
            let table = if !enabled {
                html! {
                    <p class={CARD}>
                        {"This evidence category is disabled in Settings > Learning > Review."}
                    </p>
                }
            } else if props.query.view == EvidenceView::Recognition {
                html! {
                    <RecognitionTable
                        items={data.recognition_items.clone()}
                        {review}
                    />
                }
            } else {
                html! {
                    <EvidenceTable
                        key={props.query.tab.key()}
                        items={data.items.clone()}
                        {review}
                    />
                }
            };
            html! { <>
                if props.query.tab == DashboardTab::Grammar { <GrammarCatalogueExplorer /><p class={Typography::Caption.class()}>{"Grammar observations are separate from verified grammar mastery."}</p> }
                {table}
                if !data.sets.is_empty() { <DisclosurePanel class={CARD} summary_class="cursor-theme-pointer text-sm font-semibold" summary={html! {{"Study-set acquisitions in this period"}}}><ul class="mt-3 space-y-2 text-sm text-muted">{for data.sets.iter().map(|set| html!{
                    <li key={set.set_id.clone()}>
                        {format!("{} ? {} {} items",set.title,set.item_count,set.set_kind)}
                    </li>
                })}</ul></DisclosurePanel> }
            </> }
        }
        DashboardTab::History => html! {
            <HistoryExplorer data={data.clone()} view={props.history_view} on_view={props.on_history_view.clone()}
                week_start={props.query.history_week} selected_day={props.query.history_filter.day.clone()}
                on_day={props.on_history_day.clone()} calendar={props.calendar.clone()}
                revision={props.learning_revision} refresh={props.query.revision} busy={props.busy} />
        },
        DashboardTab::Skills => {
            html! { <section class={CARD} data-stats-skills=""><h2 class={Typography::Heading.class()}>{"Recorded capabilities"}</h2><p class="mt-1 text-xs text-muted">{"Coverage and correctness describe saved observations. Missing evidence remains unassessed."}</p><div class="mt-4 grid gap-3 sm:grid-cols-2">{for data.skills.iter().map(|row| html! { <article key={row.name.clone()} class="rounded-xl border border-line bg-raised p-4"><h3 class="text-sm font-medium">{human_name(&row.name)}</h3><p class="mt-3 text-2xl font-semibold tabular-nums">{row.items}<span class="ml-2 text-xs font-normal text-muted">{"items with evidence"}</span></p><p class="mt-2 text-xs text-muted">{format!("{} observations ? {} correct",row.observations,row.correct)}</p></article> })}</div>if data.skills.is_empty() { <p class="py-8 text-center text-sm text-muted">{"No item-specific capability evidence recorded."}</p> }</section> }
        }
        DashboardTab::Games => {
            html! { <section class={CARD}><h2 class={Typography::Heading.class()}>{"Recorded games"}</h2><p class="mt-1 text-xs text-muted">{"Game scores describe completed rounds. They do not establish item recognition."}</p><div class="mt-4 divide-y divide-line">{for data.games.iter().map(|row| html!{<article key={row.name.clone()} class="flex flex-wrap justify-between gap-3 py-3 text-sm"><h3>{human_name(&row.name)}</h3><p class={Typography::Caption.class()}>{format!("{} sessions ? {} rounds ? {} correct",row.sessions,row.rounds,row.correct)}</p></article>})}</div>if data.games.is_empty() { <p class="py-8 text-center text-sm text-muted">{"No games recorded in this period."}</p> }</section> }
        }
        DashboardTab::Insights => {
            html! {
                <>
                    <section class={CARD}>
                        <h2 class={Typography::Heading.class()}>
                            {"Evidence insights"}
                        </h2>
                        <p class="mt-3 text-sm">
                            {format!("{} active days and {} assessed attempts in this period.",data.overview.active_days,data.overview.assessed)}
                        </p>
                        <p class="mt-2 text-sm text-muted">
                            {if data.overview.assessed == 0 { "Correctness is unknown because no assessed attempts were recorded.".into() } else { format!("{} of {} assessed attempts were correct. This describes recorded outcomes, not mastery.",data.overview.correct,data.overview.assessed) }}
                        </p>
                        <p class="mt-2 text-xs text-muted">
                            {format!("{} capabilities have item evidence. Unrecorded capabilities remain unassessed.",data.skills.len())}
                        </p>
                    </section>
                    <ActivityChart timeline={data.activity.clone()} />
                    <RecognitionSummary distribution={data.recognition.clone()} />
                </>
            }
        }
    };
    html! { <div class="space-y-4">
        if props.query.tab != DashboardTab::History && data.overview.sessions + data.overview.games + data.overview.study_sets == 0 && props.query.view == EvidenceView::Observations { <div class="rounded-xl border border-line bg-raised p-4 text-sm"><h2 class="font-medium">{"No recorded activity in this period"}</h2><p class="mt-1 text-muted">{"Learning history must be enabled in Settings to record activity. An empty history does not mean you have not practised."}</p></div> }
        {section}
    </div> }
}

fn human_name(value: &str) -> String {
    value
        .replace(['-', '_'], " ")
        .split_whitespace()
        .map(|word| {
            let mut chars = word.chars();
            chars.next().map_or_else(String::new, |first| {
                first.to_uppercase().collect::<String>() + chars.as_str()
            })
        })
        .collect::<Vec<_>>()
        .join(" ")
}
