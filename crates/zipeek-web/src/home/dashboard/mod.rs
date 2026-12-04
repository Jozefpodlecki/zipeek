mod activities;
mod controller;
mod learning;

use activities::{ActivityShortcuts, ContinueLearning};
use learning::LearningDashboard;
use crate::home::components::daily_word_card::DailyWordCard;
use yew::prelude::*;

#[function_component(HomeDashboard)]
pub fn home_dashboard() -> Html {
    html! {
        <>
            <h1 class="text-xl font-semibold tracking-tight sm:text-2xl">{"Home"}</h1>
            <div class="grid min-w-0 items-start gap-4 lg:grid-cols-[minmax(0,1.15fr)_minmax(0,1fr)]">
                <div class="min-w-0 space-y-4">
                    <ContinueLearning />
                    <LearningDashboard />
                </div>
                <DailyWordCard />
            </div>
            <ActivityShortcuts />
        </>
    }
}
