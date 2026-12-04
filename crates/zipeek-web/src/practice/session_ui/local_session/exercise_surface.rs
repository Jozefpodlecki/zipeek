use crate::shared::ui::ConfirmationDialog;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use yew_router::prelude::Link;

use crate::app::Route;
use crate::app::use_required_navigator;
use crate::practice::session_hooks::use_practice_session_store;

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
    pub session_id: String,
    pub children: Children,
}

#[function_component(ExerciseSurface)]
pub fn exercise_surface(props: &ExerciseSurfaceProps) -> Html {
    let store = use_practice_session_store();
    let navigator = use_required_navigator();
    let error = use_state(|| None::<String>);
    let confirm_exit = use_state(|| false);
    let on_exit = {
        let confirm_exit = confirm_exit.clone();
        Callback::from(move |_| confirm_exit.set(true))
    };
    let on_cancel = {
        let confirm_exit = confirm_exit.clone();
        Callback::from(move |()| confirm_exit.set(false))
    };
    let on_confirm = {
        let session_id = props.session_id.clone();
        let error = error.clone();
        let confirm_exit = confirm_exit.clone();
        Callback::from(move |()| {
            confirm_exit.set(false);
            match store.discard(&session_id) {
                Ok(()) => navigator.push(&Route::PracticeSetup),
                Err(failure) => error.set(Some(format!("Could not exit session: {failure:?}"))),
            }
        })
    };
    let class = match props.state {
        ExerciseSurfaceState::Preparing | ExerciseSurfaceState::Failed => {
            "relative mx-auto flex min-h-[34rem] w-full max-w-3xl flex-col justify-center rounded-2xl border border-line bg-surface/95 px-6 py-12 shadow-lg sm:px-8"
        }
        ExerciseSurfaceState::Ready => {
            "relative mx-auto w-full max-w-3xl min-h-[34rem] rounded-2xl border border-line bg-surface/95 px-5 pb-6 pt-16 shadow-lg sm:px-7"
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
            <div class="absolute right-3 top-3 z-20 flex gap-2">
            <div data-practice-leave="" title="Pause session">
            <Link<Route>
                to={Route::PracticeSetup}
                classes="inline-flex size-10 items-center justify-center rounded-lg border border-line bg-surface text-ink hover:border-brand-action hover:bg-accent-soft focus-visible:outline focus-visible:outline-2 focus-visible:outline-accent"
            >
                <Icon data={IconData::LUCIDE_PAUSE} width="19" height="19" />
                <span class="sr-only">{"Pause session"}</span>
            </Link<Route>>
            </div>
            <button type="button" title="Exit session" aria-label="Exit session" class="inline-flex size-10 items-center justify-center rounded-lg border border-line bg-surface text-ink hover:bg-accent-soft focus-visible:outline-2 focus-visible:outline-accent" onclick={on_exit} data-practice-exit="">
                <Icon data={IconData::LUCIDE_LOG_OUT} width="19" height="19" />
            </button>
            </div>
            if let Some(message) = error.as_ref() { <p role="alert" class="text-sm text-muted">{message}</p> }
            if *confirm_exit { <ConfirmationDialog title="Exit practice?" description="Discard this unfinished session? Completed learning history is kept." confirm_label="Discard session" {on_cancel} {on_confirm}/> }
            {for props.children.iter()}
        </section>
    }
}
