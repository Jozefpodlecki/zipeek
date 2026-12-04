use crate::app::Route;
use crate::courses::CourseProgressStore;
use crate::platform::storage::use_local_storage;
use crate::practice::use_practice_session_inventory;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use yew_router::prelude::Link;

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
            Route::LocalPracticeSession { id: session.id.clone() },
            if session.is_completed() { "View practice results" } else { "Resume practice" },
            "Return to your saved Practice session.",
        ),
        None => (Route::PracticeSetup, "Start practice", "Choose exercises and learning material for your next session."),
    };
    let progress = CourseProgressStore::new(use_local_storage()).load();
    html! {
        <section class="rounded-xl border border-line bg-surface p-4 sm:p-5" data-home-continue="">
            <h2 class="text-lg font-semibold">{"Continue learning"}</h2>
            <div class="mt-3 flex flex-wrap items-center justify-between gap-3">
                <div class="min-w-0 flex-1">
                    <h3 class="text-sm font-medium">{"Practice"}</h3>
                    <p class="mt-1 text-sm text-muted">{detail}</p>
                </div>
                <Link<Route> to={route} classes="inline-flex min-h-10 items-center gap-2 rounded-lg bg-brand-action px-4 py-2 text-sm font-semibold text-white hover:bg-brand-hover focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent">
                    <Icon data={IconData::LUCIDE_PLAY} width="16px" height="16px" />{label}
                </Link<Route>>
            </div>
            if let Err(error) = inventory.result.as_ref() {
                <p class="mt-2 text-xs text-muted" role="alert">{format!("Saved Practice could not be checked: {error}")}</p>
            }
            <div class="mt-4 flex flex-wrap items-center justify-between gap-3 border-t border-line pt-3">
                <div class="min-w-0 flex-1">
                    <h3 class="text-sm font-medium">{"Courses"}</h3>
                    {match progress {
                        Ok(progress) if !progress.pinyin_passed.is_empty() || !progress.grammar_steps.is_empty() || !progress.grammar_assessments.is_empty() => html! {
                            <p class="mt-1 text-sm text-muted" data-home-course-progress="">{format!("{} Pinyin lessons passed · {} grammar checkpoints · {} grammar assessments", progress.pinyin_passed.len(), progress.grammar_steps.len(), progress.grammar_assessments.len())}</p>
                        },
                        Ok(_) => html! { <p class="mt-1 text-sm text-muted">{"Explore vocabulary, Pinyin, grammar and characters."}</p> },
                        Err(error) => html! { <p class="mt-1 text-sm text-muted" role="alert">{error}</p> },
                    }}
                </div>
                <Link<Route> to={Route::Courses} classes="inline-flex min-h-10 items-center gap-2 rounded-lg border border-line px-3 text-sm font-medium hover:border-accent focus-visible:outline-2 focus-visible:outline-accent">{"Open courses"}<Icon data={IconData::LUCIDE_CHEVRON_RIGHT} width="16px" height="16px" /></Link<Route>>
            </div>
        </section>
    }
}

#[function_component(ActivityShortcuts)]
pub fn activity_shortcuts() -> Html {
    html! {
        <section class="space-y-2" aria-labelledby="home-tools-heading">
            <h2 id="home-tools-heading" class="text-base font-semibold">{"Learning tools"}</h2>
            <nav class="grid grid-cols-2 gap-2 sm:grid-cols-3 xl:grid-cols-6" data-home-tools="" aria-label="Learning tools">
                {for [
                    (Route::Browse, "Dictionary", IconData::LUCIDE_BOOK_OPEN),
                    (Route::WriteHanzi, "Write Hanzi", IconData::LUCIDE_FILE_TEXT),
                    (Route::RecognizeHanzi, "Recognize Hanzi", IconData::LUCIDE_SCAN_LINE),
                    (Route::Sentences, "Sentences", IconData::LUCIDE_FILE_TEXT),
                    (Route::Games, "Games", IconData::LUCIDE_GAMEPAD),
                    (Route::Discover, "Discover", IconData::LUCIDE_SHUFFLE),
                ].into_iter().map(|(route, label, icon)| html! {
                    <Link<Route> to={route} classes="flex min-h-12 items-center gap-2 rounded-lg border border-line bg-surface px-3 py-2 text-sm font-medium hover:border-accent hover:bg-raised focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent">
                        <span class="shrink-0 text-accent"><Icon data={icon} width="18px" height="18px" /></span>
                        <span>{label}</span>
                    </Link<Route>>
                })}
            </nav>
        </section>
    }
}
