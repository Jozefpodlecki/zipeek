use yew::prelude::*;
use yew_icons::IconData;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::IconButton;

use super::exit_dialog::*;
use crate::platform::desktop::application_windows::SessionWindowClose;
use wasm_bindgen_futures::spawn_local;
use zipeek_services::AppServices;

#[derive(Clone, Copy, PartialEq, Eq)]
enum ExitPrompt {
    Hidden,
    Choose,
}

#[derive(Properties, PartialEq)]
pub struct SessionControlsProps {
    pub on_pause: Callback<MouseEvent>,
    pub on_exit_pending: Callback<bool>,
    pub on_discard: Callback<()>,
    pub on_finish_endless: Callback<MouseEvent>,
    pub can_finish: bool,
    pub error: Option<AttrValue>,
    pub history_error: Option<AttrValue>,
    pub on_retry_history: Callback<MouseEvent>,
}

#[function_component(SessionControls)]
pub fn session_controls(props: &SessionControlsProps) -> Html {
    let prompt = use_state_eq(|| ExitPrompt::Hidden);
    let services = use_context::<AppServices>().expect("Application services provider is required");
    let close_request = use_context::<SessionWindowClose>();
    {
        let prompt = prompt.clone();
        let pending = props.on_exit_pending.clone();
        use_effect_with(close_request, move |request| {
            if let Some(request) = request
                && request.requested()
            {
                pending.emit(true);
                prompt.set(ExitPrompt::Choose);
                request.handled();
            }
        });
    }
    let on_exit = {
        let prompt = prompt.clone();
        let pending = props.on_exit_pending.clone();
        Callback::from(move |_: MouseEvent| {
            pending.emit(true);
            prompt.set(ExitPrompt::Choose);
        })
    };
    let on_cancel = {
        let prompt = prompt.clone();
        let pending = props.on_exit_pending.clone();
        let service = services.window();
        Callback::from(move |()| {
            prompt.set(ExitPrompt::Hidden);
            pending.emit(false);
            let service = service.clone();
            spawn_local(async move {
                if let Err(error) = service.cancel_close().await {
                    log::error!("Cannot cancel session window closure: {error}");
                }
            });
        })
    };
    let on_choose = {
        let prompt = prompt.clone();
        let save = props.on_pause.clone();
        let finish = props.on_finish_endless.clone();
        let discard = props.on_discard.clone();
        let can_finish = props.can_finish;
        Callback::from(
            move |(intent, event): (SessionExitIntent, MouseEvent)| match intent {
                SessionExitIntent::Suspend => {
                    prompt.set(ExitPrompt::Hidden);
                    save.emit(event);
                }
                SessionExitIntent::Finish if can_finish => {
                    prompt.set(ExitPrompt::Hidden);
                    finish.emit(event);
                }
                SessionExitIntent::Discard => {
                    prompt.set(ExitPrompt::Hidden);
                    discard.emit(());
                }
                SessionExitIntent::Finish => {}
            },
        )
    };
    html! {
        <>
            <div
                class="absolute left-3 right-3 top-3 z-40 flex items-center justify-end gap-2"
                data-practice-session-controls=""
            >
                if let Some(error) = &props.history_error {
                    <IconButton
                        title={format!("Retry saving learning evidence: {error}")}
                        label="Retry saving learning evidence"
                        on_click={props.on_retry_history.clone()}
                        class="inline-flex size-10 shrink-0 items-center justify-center rounded-lg border border-line bg-surface text-danger hover:bg-accent-soft focus-visible:outline-2 focus-visible:outline-accent"
                        data={DataAttributes::default().with("data-practice-history-retry", "")}
                        icon={IconData::LUCIDE_REFRESH_CW}
                        width="19px"
                        height="19px"
                    />
                }
                <IconButton
                    title="Leave practice"
                    label="Leave practice"
                    on_click={on_exit}
                    class="inline-flex size-10 shrink-0 items-center justify-center rounded-lg border border-line bg-surface text-ink hover:bg-accent-soft focus-visible:outline-2 focus-visible:outline-accent"
                    data={DataAttributes::default().with("data-practice-exit", "")}
                    icon={IconData::LUCIDE_LOG_OUT}
                    width="19px"
                    height="19px"
                />
            </div>
            if let Some(error) = &props.error {
                <p
                    role="alert"
                    class="mb-3 text-sm text-danger"
                >{error.clone()}</p>
            }
            {match *prompt {
                ExitPrompt::Hidden => Html::default(),
                ExitPrompt::Choose => html! {
                    <SessionExitDialog
                        can_finish={props.can_finish}
                        {on_choose}
                        on_cancel={on_cancel.clone()}
                    />
                },
            }}
        </>
    }
}
