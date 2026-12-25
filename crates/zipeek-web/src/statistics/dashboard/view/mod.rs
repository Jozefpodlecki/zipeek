use zipeek_ui::typography::Typography;
mod charts;
mod explorers;
mod history;
mod loader;
mod request_queue;
mod sections;
pub mod state;
mod toolbar;

use crate::shared::notifications::Revision;
use zipeek_plugin_web::contexts::notifications::use_notification_bus;
use crate::simulator::SimulatorTaskContext;
use crate::simulator::*;
use history::HistoryView;
use loader::{LoadState, use_history_calendar, use_statistics};
use sections::StatisticsSection;
use state::{DashboardAction, DashboardState};
use toolbar::{DashboardToolbar, PageControls};
use yew::prelude::*;
use zipeek_ui::button::Button;

pub const CONTROL: &str = "inline-flex min-h-10 items-center justify-center gap-2 rounded-lg border border-line bg-surface px-3 py-2 text-sm text-ink hover:bg-raised focus-visible:outline-2 focus-visible:outline-accent disabled:opacity-40";
pub const CARD: &str = "rounded-2xl border border-line bg-surface p-4 sm:p-5";

#[function_component(RecordedStatistics)]
pub fn recorded_statistics() -> Html {
    let cap_notifications = use_notification_bus();
    let state = use_reducer_eq(DashboardState::initial);
    let history_view = use_state_eq(HistoryView::default);
    let revision = use_reducer_eq(Revision::default);
    let simulator = use_context::<SimulatorTaskContext>();
    let phase = simulator
        .as_ref()
        .filter(|context| context.state.mode == RunMode::Replace)
        .map(|context| context.state.phase);
    let paused = matches!(phase, Some(TaskPhase::Running | TaskPhase::Stopping));
    {
        let revision = revision.dispatcher();
        let dashboard = state.dispatcher();
        let notifications = cap_notifications.learning.clone();
        use_effect_with((), move |_| {
            let subscription = notifications.subscribe(move || {
                dashboard.dispatch(DashboardAction::HistoryChanged);
                revision.dispatch(());
            });
            move || drop(subscription)
        });
    }
    let loaded = use_statistics((*state).clone(), revision.0, phase);
    let calendar = use_history_calendar(&state, revision.0, phase);
    let busy = matches!(loaded, LoadState::Loading | LoadState::Refreshing(_));
    let retry = {
        let state = state.clone();
        Callback::from(move |_: MouseEvent| state.dispatch(DashboardAction::Refresh))
    };
    let on_section = {
        let state = state.clone();
        Callback::from(move |tab| state.dispatch(DashboardAction::Section(tab)))
    };
    let on_history_view = {
        let history_view = history_view.clone();
        Callback::from(move |view| history_view.set(view))
    };
    let on_history_day = {
        let state = state.clone();
        Callback::from(move |day| state.dispatch(DashboardAction::HistoryDay(day)))
    };
    let content = if paused {
        html! {
            <div
                class={CARD}
                role="status"
            >
                <h2 class={Typography::Heading.class()}>
                    {"Simulation in progress"}
                </h2>
                <p class="mt-2 text-sm text-muted">
                    {"Statistics will reload the stored data when the simulator finishes or stops."}
                </p>
            </div>
        }
    } else {
        match &loaded {
            LoadState::Loading => {
                html! {
                    <div
                        role="status"
                        aria-live="polite"
                        class="space-y-4"
                    >
                        <span class="sr-only">
                            {"Loading statistics"}
                        </span>
                        <div class="grid grid-cols-2 gap-3 lg:grid-cols-4">
                            {for (0..4).map(|_| html! {
                                <div class={classes!(CARD, "space-y-3", "motion-safe:animate-pulse")}>
                                    <div class="h-3 w-2/3 rounded bg-raised"/>
                                    <div class="h-7 w-1/3 rounded bg-raised"/>
                                </div>
                            })}
                        </div>
                        <div class={classes!(CARD, "space-y-4", "motion-safe:animate-pulse")}>
                            <div class="h-4 w-1/3 rounded bg-raised"/>
                            <div class="flex h-36 items-end gap-2">
                                {for (0..20).map(|index| html! {
                                    <div
                                        class="flex-1 rounded-t bg-raised"
                                        style={format!("height:{}%", 25 + (index * 17 % 70))}
                                    />
                                })}
                            </div>
                        </div>
                    </div>
                }
            }
            LoadState::Failed(message) => {
                html! {
                    <div
                        class={CARD}
                        role="alert"
                    >
                        <h2 class={Typography::Heading.class()}>
                            {"Statistics could not load"}
                        </h2>
                        <p class="my-3 break-words text-sm text-muted">
                            {message}
                        </p>
                        <Button
                            class={CONTROL}
                            on_click={retry}
                        >
                            {"Try again"}
                        </Button>
                    </div>
                }
            }
            LoadState::Ready(data) | LoadState::Refreshing(data) => {
                html! {
                    <StatisticsSection
                        query={(*state).clone()}
                        data={data.clone()}
                        {on_section}
                        history_view={*history_view}
                        {on_history_view}
                        {on_history_day}
                        calendar={calendar.clone()}
                        learning_revision={revision.0}
                        {busy}
                    />
                }
            }
        }
    };
    let page = match &loaded {
        LoadState::Ready(data) | LoadState::Refreshing(data) if !paused => Some(data.clone()),
        _ => None,
    };
    html! {
        <section
            class="space-y-5"
            data-stats-recorded-activity=""
        >
            <DashboardToolbar
                state={state.clone()}
                refreshing={matches!(loaded, LoadState::Refreshing(_))}
            />
            <section
                aria-label={state.tab.label()}
                data-stats-recorded-panel={state.tab.key()}
                class="space-y-4"
                aria-busy={matches!(loaded, LoadState::Loading | LoadState::Refreshing(_)).to_string()}
            >
                if matches!(loaded, LoadState::Refreshing(_)) {
                    <p
                        class="flex items-center gap-2 text-xs text-muted"
                        role="status"
                    >{"Updating recorded activities…"}</p>
                }
                {content}
            </section>
            if state.tab.explorer() {
                if let Some(data) = page { <PageControls state={state} data={data} {busy} /> }
            }
        </section>
    }
}
