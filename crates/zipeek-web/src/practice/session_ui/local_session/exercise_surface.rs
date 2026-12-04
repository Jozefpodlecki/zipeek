use yew::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ExerciseSurfaceState {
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
pub struct ExerciseSurfaceProps {
    pub state: ExerciseSurfaceState,
    pub children: Children,
}

#[function_component(ExerciseSurface)]
pub fn exercise_surface(props: &ExerciseSurfaceProps) -> Html {
    let class = match props.state {
        ExerciseSurfaceState::Preparing | ExerciseSurfaceState::Failed => {
            "relative mx-auto flex w-full max-w-3xl flex-col rounded-2xl border border-line bg-surface/95 px-6 py-12 shadow-lg sm:px-8"
        }
        ExerciseSurfaceState::Ready => {
            "relative mx-auto w-full max-w-3xl rounded-2xl border border-line bg-surface/95 px-5 pb-6 pt-16 shadow-lg sm:px-7"
        }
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
