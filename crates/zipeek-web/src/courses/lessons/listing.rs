use super::{
    mosaic::CourseMosaic,
    track_navigation::{CourseTrack, CourseTrackNavigation},
};
use crate::app::routing::GameId;
use crate::app::routing::Route;
use yew::prelude::*;
use yew_router::prelude::*;

#[function_component(CoursesPage)]
pub fn courses_page() -> Html {
    html! {
        <section data-component="courses-page" class="mx-auto flex w-full max-w-[1500px] flex-col gap-3 py-1 lg:h-full lg:min-h-0 lg:overflow-hidden">
            <CourseTrackNavigation active={CourseTrack::Grammar} />
            <CourseMosaic />
            <section data-component="classifier-grammar" class="rounded-xl border border-line bg-surface p-4 shadow-sm">
                <h2 class="text-lg font-bold text-ink">{"Classifiers (量词)"}</h2>
                <p class="mt-2 text-sm leading-6 text-muted">
                    {"Classifiers belong to grammar: quantity phrases typically place a classifier between a number or demonstrative and a noun. Practice the pattern in Classifier Market."}
                </p>
                <Link<Route>
                    to={GameId::ClassifierMarket.route()}
                    classes="mt-3 inline-flex rounded-xl bg-brand-action px-4 py-2.5 text-sm font-semibold text-white no-underline hover:bg-brand-hover focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent"
                >
                    {"Practice classifiers"}
                </Link<Route>>
            </section>
        </section>
    }
}
