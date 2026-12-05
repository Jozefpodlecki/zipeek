use crate::practice::ContinueExerciseKind;

use crate::practice::ContinueExercise;
use yew::prelude::*;
use yew_icons::{Icon, IconData};

use super::{context::use_hunt_session, exit::HuntExit};

#[function_component(HuntControls)]
pub fn hunt_controls() -> Html {
    let context = use_hunt_session();

    let completed = context.board().is_some_and(|board| board.complete());
    let has_selection = context
        .board()
        .is_some_and(|board| !board.selected.is_empty());
    let on_hint = {
        let context = context.clone();
        Callback::from(move |_: MouseEvent| context.request_hint())
    };
    let on_reveal = {
        let context = context.clone();
        Callback::from(move |_: MouseEvent| context.reveal_word())
    };
    let on_next = {
        let context = context.clone();
        Callback::from(move |_: MouseEvent| context.next_round())
    };
    let last_round = context.is_last_round();
    let on_host_continue = {
        let context = context.clone();
        Callback::from(move |_: MouseEvent| context.continue_session())
    };

    let completion_action = {
        if completed && context.hosted() {
            html! {
                <ContinueExercise on_continue={on_host_continue} kind={ContinueExerciseKind::CharacterHunt} />
            }
        } else if completed && !last_round {
            html! {
                <button
                    type="button"
                    data-hunt-next=""
                    aria-label="Continue" title="Continue"
                    onclick={on_next}
                    class="grid size-11 place-items-center rounded-lg bg-brand-action text-white"
                >
                    <Icon data={IconData::LUCIDE_ARROW_RIGHT} width="20px" height="20px" />
                </button>
            }
        } else if completed && last_round {
            html! {
                <a
                    href="#/practice"
                    data-hunt-new-practice=""
                    class="inline-flex min-h-12 items-center rounded-xl bg-brand-action px-6 py-2 font-semibold text-white no-underline"
                >
                    {"Practice again"}
                </a>
            }
        } else {
            Html::default()
        }
    };
    let reveal_control = {
        if context.consecutive_misses() >= 7 && !completed {
            html! {
                <button
                    type="button"
                    data-hunt-reveal=""
                    aria-label="Reveal word" title="Reveal word"
                    onclick={on_reveal}
                    class="grid size-11 place-items-center rounded-lg border border-line hover:border-accent"
                >
                    <Icon data={IconData::LUCIDE_EYE} width="20px" height="20px" />
                </button>
            }
        } else {
            Html::default()
        }
    };

    html! {
        <footer
            data-hunt-actions=""
            class="flex flex-wrap items-center justify-between gap-2"
        >
            <div
                class="flex flex-wrap items-center gap-2"
            >
                <button
                    type="button"
                    data-hunt-hint=""
                    aria-label="Hint" title="Hint"
                    onclick={on_hint}
                    disabled={completed || has_selection}
                    class="grid size-11 place-items-center rounded-lg border border-line hover:border-accent disabled:opacity-40"
                >
                    <Icon data={IconData::LUCIDE_HELP_CIRCLE} width="20px" height="20px" />
                </button>
                {reveal_control}
            </div>
            <div
                class="flex items-center gap-2"
            >
                {if !context.hosted() { html! { <HuntExit /> } } else { Html::default() }}
                {completion_action}
            </div>
        </footer>
    }
}
