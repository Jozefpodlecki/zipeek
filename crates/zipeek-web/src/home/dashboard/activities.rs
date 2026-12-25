use crate::app::Route;
use crate::practice::use_practice_session_inventory;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use yew_router::prelude::*;
use zipeek_ui::typography::Typography;

#[function_component(ContinueLearning)]
pub fn continue_learning() -> Html {
    let inventory = use_practice_session_inventory();
    let saved = inventory
        .result
        .as_ref()
        .as_ref()
        .ok()
        .and_then(|inventory| inventory.sessions.first());
    let (route, label, detail) = match saved {
        Some(session) => (
            Route::LocalPracticeSession {
                id: session.id.to_string(),
            },
            if session.is_completed() {
                "View practice results"
            } else {
                "Resume practice"
            },
            "Return to your saved Practice session.",
        ),
        None => (
            Route::PracticeSetup,
            "Start practice",
            "Choose your next exercise.",
        ),
    };
    html! {
        <section
            class="flex min-w-0 flex-col gap-3"
            data-home-continue=""
        >
            <Link<Route> to={route} classes="group flex min-w-0 flex-1 flex-col justify-between gap-3 rounded-xl border border-line bg-surface p-4 hover:border-accent focus-visible:outline-2 focus-visible:outline-accent sm:p-5">
                <div class="flex items-center justify-between"><Icon data={IconData::LUCIDE_REFRESH_CW} width="24px" height="24px" class="text-accent"/><span title={label} class="grid size-10 place-items-center rounded-lg bg-brand-action text-white"><Icon data={IconData::LUCIDE_PLAY} width="20px" height="20px"/><span class="sr-only">{label}</span></span></div>
                <div><h2 class={Typography::SectionTitle.class()}>{"Practice"}</h2><p class="mt-1 text-sm text-muted">{detail}</p></div>
            </Link<Route>>
            if let Err(error) = inventory.result.as_ref() { <p class={Typography::Caption.class()} role="alert">{format!("Saved Practice could not be checked: {error}")}</p> }
            <Link<Route> to={Route::Courses} classes="group flex min-w-0 flex-1 flex-col justify-between gap-3 rounded-xl border border-line bg-surface p-4 hover:border-accent focus-visible:outline-2 focus-visible:outline-accent sm:p-5">
                <div class="flex items-center justify-between"><Icon data={IconData::LUCIDE_GRADUATION_CAP} width="24px" height="24px" class="text-accent"/><span title="Open courses" class="grid size-10 place-items-center rounded-lg border border-line text-accent"><Icon data={IconData::LUCIDE_ARROW_RIGHT} width="20px" height="20px"/><span class="sr-only">{"Open courses"}</span></span></div>
                <div><h2 class={Typography::SectionTitle.class()}>{"Courses"}</h2><p class="mt-1 text-sm text-muted" data-home-course-progress="">{"Explore your learning material"}</p></div>
            </Link<Route>>
        </section>
    }
}
