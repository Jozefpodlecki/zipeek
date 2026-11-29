use yew::prelude::*;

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
        ExerciseSurfaceState::Preparing => {
            "mx-auto w-full max-w-xl rounded-2xl border border-line bg-surface/95 px-6 py-8 shadow-lg sm:px-10 sm:py-10"
        }
        ExerciseSurfaceState::Failed => {
            "practice-round flex min-h-[50dvh] flex-col items-center justify-center gap-4"
        }
        ExerciseSurfaceState::Ready => "practice-round space-y-6",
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
            {for props.children.iter()}
        </section>
    }
}
