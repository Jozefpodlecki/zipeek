use zipeek_plugin_web::practice::feedback::ContinueExerciseKind;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::IconButton;
use zipeek_ui::layout::FlowStyle;

use yew::prelude::*;
use yew_icons::IconData;
use zipeek_plugin_web::practice::feedback::ContinueExercise;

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
                <ContinueExercise
                    on_continue={on_host_continue}
                    kind={ContinueExerciseKind::CharacterHunt}
                />
            }
        } else if completed && !last_round {
            html! {
                <IconButton
                    label="Continue"
                    title="Continue"
                    on_click={on_next}
                    class="grid size-11 place-items-center rounded-lg bg-brand-action text-white"
                    data={DataAttributes::default().with("data-hunt-next", "")}
                    icon={IconData::LUCIDE_ARROW_RIGHT}
                    width="20px"
                    height="20px"
                />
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
                <IconButton
                    label="Reveal word"
                    title="Reveal word"
                    on_click={on_reveal}
                    class="grid size-11 place-items-center rounded-lg border border-line hover:border-accent"
                    data={DataAttributes::default().with("data-hunt-reveal", "")}
                    icon={IconData::LUCIDE_EYE}
                    width="20px"
                    height="20px"
                />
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
                class={FlowStyle::ActionRow.class()}
            >
                <IconButton
                    label="Hint"
                    title="Show the order of an unfinished word"
                    on_click={on_hint}
                    disabled={completed || has_selection}
                    class="grid size-11 place-items-center rounded-lg border border-line hover:border-accent disabled:opacity-40"
                    data={DataAttributes::default().with("data-hunt-hint", "")}
                    icon={IconData::LUCIDE_LIGHTBULB}
                    width="20px"
                    height="20px"
                />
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
