use yew::prelude::*;
use yew_icons::{Icon, IconData};
use yew_router::prelude::Link;

use crate::route::Route;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum ExerciseSurfaceState {
    Preparing,
    Failed,
    Ready,
}

impl ExerciseSurfaceState {
    fn as_str(self) -> &'static str {
        match self {
            Self::Preparing => "preparing",
            Self::Failed => "failed",
            Self::Ready => "ready",
        }
    }
}

#[derive(Properties, PartialEq)]
pub(super) struct ExerciseSurfaceProps {
    pub state: ExerciseSurfaceState,
    pub children: Children,
}

#[function_component(ExerciseSurface)]
pub(super) fn exercise_surface(props: &ExerciseSurfaceProps) -> Html {
    let class = match props.state {
        ExerciseSurfaceState::Preparing | ExerciseSurfaceState::Failed => {
            "relative mx-auto flex min-h-[34rem] w-full max-w-3xl flex-col justify-center rounded-2xl border border-line bg-surface/95 px-6 py-12 shadow-lg sm:px-8"
        }
        ExerciseSurfaceState::Ready => "relative mx-auto w-full max-w-3xl min-h-[34rem] rounded-2xl border border-line bg-surface/95 px-5 pb-6 pt-16 shadow-lg sm:px-7",
    };
    html! {
        <section
            class={class}
            data-component="practice-session-exercise"
            data-state={props.state.as_str()}
            data-practice-local-session=""
            data-practice-session-preparing={
                (props.state == ExerciseSurfaceState::Preparing).then_some(AttrValue::from(""))
            }
        >
            <div data-practice-leave="">
            <Link<Route>
                to={Route::PracticeSetup}
                classes="absolute right-3 top-3 z-20 inline-flex size-10 items-center justify-center rounded-lg border border-line bg-surface text-ink hover:border-brand-action hover:bg-accent-soft focus-visible:outline focus-visible:outline-2 focus-visible:outline-accent"
            >
                <Icon data={IconData::LUCIDE_X} width="19" height="19" />
                <span class="sr-only">{"Leave session"}</span>
            </Link<Route>>
            </div>
            {for props.children.iter()}
        </section>
    }
}
