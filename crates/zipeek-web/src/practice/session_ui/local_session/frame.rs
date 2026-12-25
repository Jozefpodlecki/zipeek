use yew::prelude::*;

use zipeek_application::practice::SessionMode;
use zipeek_application::practice::session::PracticeSession;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ExercisePosition {
    Fixed { number: usize, total: usize },
    Endless { number: usize },
}

impl ExercisePosition {
    pub fn from_session(saved: &PracticeSession) -> Self {
        let number = saved.current + 1;
        match saved.session_mode {
            SessionMode::Fixed => Self::Fixed {
                number,
                total: saved.steps.len(),
            },
            SessionMode::Endless => Self::Endless { number },
        }
    }

    fn label(self) -> String {
        match self {
            Self::Fixed { number, total } => format!("Exercise {number} of {total}"),
            Self::Endless { number } => format!("Exercise {number}"),
        }
    }
}

#[derive(Properties, PartialEq)]
pub struct ExerciseFrameProps {
    pub position: ExercisePosition,
    pub children: Children,
}

#[function_component(ExerciseFrame)]
pub fn exercise_frame(props: &ExerciseFrameProps) -> Html {
    let position = props.position.label();
    html! {
        <section
            class="relative mx-auto flex w-full max-w-3xl flex-col items-center"
            aria-label={position}
            data-practice-exercise-frame=""
        >
            <div
                class="w-full"
                data-practice-exercise-body=""
            >
                {for props.children.iter()}
            </div>
        </section>
    }
}
