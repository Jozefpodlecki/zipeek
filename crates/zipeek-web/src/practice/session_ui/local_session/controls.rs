use yew::prelude::*;
use yew_icons::{Icon, IconData};

use crate::shared::ui::{ConfirmationActionPresentation, ConfirmationDialog};

use super::exit_dialog::{SessionExitDialog, SessionExitIntent};

#[derive(Clone, Copy, PartialEq, Eq)]
enum ExitPrompt {
    Hidden,
    Choose,
    ConfirmDiscard,
}

#[derive(Properties, PartialEq)]
pub struct SessionControlsProps {
    pub on_pause: Callback<MouseEvent>,
    pub on_discard: Callback<()>,
    pub on_finish_endless: Callback<MouseEvent>,
    pub can_finish: bool,
    pub timeline: Html,
    pub error: Option<AttrValue>,
}

#[function_component(SessionControls)]
pub fn session_controls(props: &SessionControlsProps) -> Html {
    let prompt = use_state_eq(|| ExitPrompt::Hidden);
    let on_exit = {
        let prompt = prompt.clone();
        Callback::from(move |_: MouseEvent| prompt.set(ExitPrompt::Choose))
    };
    let on_cancel = {
        let prompt = prompt.clone();
        Callback::from(move |()| prompt.set(ExitPrompt::Hidden))
    };
    let on_choose = {
        let prompt = prompt.clone();
        let save = props.on_pause.clone();
        let finish = props.on_finish_endless.clone();
        let can_finish = props.can_finish;
        Callback::from(move |(intent, event): (SessionExitIntent, MouseEvent)| {
            match intent {
                SessionExitIntent::Suspend => {
                    prompt.set(ExitPrompt::Hidden);
                    save.emit(event);
                }
                SessionExitIntent::Finish if can_finish => {
                    prompt.set(ExitPrompt::Hidden);
                    finish.emit(event);
                }
                SessionExitIntent::Discard => prompt.set(ExitPrompt::ConfirmDiscard),
                SessionExitIntent::Finish => {}
            }
        })
    };
    let on_confirm = {
        let prompt = prompt.clone();
        let discard = props.on_discard.clone();
        Callback::from(move |()| {
            prompt.set(ExitPrompt::Hidden);
            discard.emit(());
        })
    };
    html! {
        <>
            <div class="absolute left-3 right-3 top-3 z-40 flex items-center gap-3" data-practice-session-controls="">
                <div class="min-w-0 flex-1">{props.timeline.clone()}</div>
                <button type="button" title="Leave practice" aria-label="Leave practice"
                    data-practice-exit="" onclick={on_exit}
                    class="inline-flex size-10 shrink-0 items-center justify-center rounded-lg border border-line bg-surface text-ink hover:bg-accent-soft focus-visible:outline-2 focus-visible:outline-accent">
                    <Icon data={IconData::LUCIDE_LOG_OUT} width="19px" height="19px" />
                </button>
            </div>
            if let Some(error) = &props.error {
                <p role="alert" class="mb-3 text-sm text-danger">{error.clone()}</p>
            }
            {match *prompt {
                ExitPrompt::Hidden => Html::default(),
                ExitPrompt::Choose => html! {
                    <SessionExitDialog can_finish={props.can_finish} {on_choose} on_cancel={on_cancel.clone()} />
                },
                ExitPrompt::ConfirmDiscard => html! {
                    <ConfirmationDialog title="Discard practice?"
                        description="Discard this unfinished session? Completed learning history is kept."
                        confirm_label="Discard session"
                        action_presentation={ConfirmationActionPresentation::Icons}
                        {on_cancel} {on_confirm} />
                },
            }}
        </>
    }
}
