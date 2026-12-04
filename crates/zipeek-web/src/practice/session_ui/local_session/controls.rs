use yew::prelude::*;
use yew_icons::{Icon, IconData};

use crate::shared::ui::{ConfirmationActionPresentation, ConfirmationDialog};

#[derive(Properties, PartialEq)]
pub struct SessionControlsProps {
    pub on_pause: Callback<MouseEvent>,
    pub on_discard: Callback<()>,
    pub error: Option<AttrValue>,
}

#[function_component(SessionControls)]
pub fn session_controls(props: &SessionControlsProps) -> Html {
    let confirm_exit = use_state_eq(|| false);
    let on_exit = {
        let confirm_exit = confirm_exit.clone();
        Callback::from(move |_: MouseEvent| confirm_exit.set(true))
    };
    let on_cancel = {
        let confirm_exit = confirm_exit.clone();
        Callback::from(move |()| confirm_exit.set(false))
    };
    let on_confirm = {
        let confirm_exit = confirm_exit.clone();
        let on_discard = props.on_discard.clone();
        Callback::from(move |()| {
            confirm_exit.set(false);
            on_discard.emit(());
        })
    };
    html! {
        <>
            <div class="absolute right-3 top-3 z-40 flex gap-2">
                <button type="button" title="Pause session" aria-label="Pause session"
                    data-practice-leave="" onclick={props.on_pause.clone()}
                    class="inline-flex size-10 items-center justify-center rounded-lg border border-line bg-surface text-ink hover:bg-accent-soft focus-visible:outline-2 focus-visible:outline-accent">
                    <Icon data={IconData::LUCIDE_PAUSE} width="19" height="19" />
                    <span class="sr-only">{"Pause session"}</span>
                </button>
                <button type="button" title="Exit session" aria-label="Exit session"
                    data-practice-exit="" onclick={on_exit}
                    class="inline-flex size-10 items-center justify-center rounded-lg border border-line bg-surface text-ink hover:bg-accent-soft focus-visible:outline-2 focus-visible:outline-accent">
                    <Icon data={IconData::LUCIDE_LOG_OUT} width="19" height="19" />
                </button>
            </div>
            if let Some(error) = &props.error {
                <p role="alert" class="mb-3 text-sm text-danger">{error.clone()}</p>
            }
            if *confirm_exit {
                <ConfirmationDialog
                    title="Exit practice?"
                    description="Discard this unfinished session? Completed learning history is kept."
                    confirm_label="Discard session"
                    action_presentation={ConfirmationActionPresentation::Icons}
                    {on_cancel}
                    {on_confirm}
                />
            }
        </>
    }
}
