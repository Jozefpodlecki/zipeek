mod activity;
mod grammar_catalogue;
mod home_summary;
mod recognition;
mod records;
mod source;
mod view;

pub use home_summary::{LearningSummary, LearningSummaryError};
use view::RecordedStatistics;
use yew::prelude::*;

#[function_component(StatsPage)]
pub fn stats_page() -> Html {
    html! { <main class="mx-auto w-full max-w-[1520px] space-y-4 px-4 py-5 sm:px-6" data-stats-page="" data-component="stats-page"><RecordedStatistics /></main> }
}
