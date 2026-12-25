use gloo::events::EventListener;
use wasm_bindgen::JsCast;
use web_sys::{HtmlDialogElement, HtmlElement};
use yew::create_portal;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::IconButton;

use crate::platform::browser::use_browser_document;
use zipeek_plugin_web::contexts::notifications::use_notification_service;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SessionExitIntent {
    Suspend,
    Finish,
    Discard,
}

#[derive(Properties, PartialEq)]
pub struct SessionExitDialogProps {
    pub can_finish: bool,
    pub on_choose: Callback<(SessionExitIntent, MouseEvent)>,
    pub on_cancel: Callback<()>,
}

#[function_component(SessionExitDialog)]
pub fn session_exit_dialog(props: &SessionExitDialogProps) -> Html {
    let document = use_browser_document();
    let notifications = use_notification_service();
    let panel = use_node_ref();
    let cancel = use_node_ref();
    {
        let document = document.clone();
        let panel = panel.clone();
        let cancel = cancel.clone();
        let on_cancel = props.on_cancel.clone();
        use_effect_with((), move |_| {
            let previous = document
                .active_element()
                .and_then(|element| element.dyn_into::<HtmlElement>().ok());
            let dialog = panel.cast::<HtmlDialogElement>();
            let listener = dialog.as_ref().and_then(|dialog| {
                let on_cancel = on_cancel.clone();
                let listener = EventListener::new(dialog, "close", move |_| on_cancel.emit(()));
                if let Err(error) = dialog.show_modal() {
                    log::error!("Cannot open Practice exit dialog: {error:?}");
                    return None;
                }
                if let Some(button) = cancel.cast::<HtmlElement>() {
                    let _ = button.focus();
                }
                Some(listener)
            });
            if listener.is_none() {
                notifications.error("Could not open Practice exit dialog");
                on_cancel.emit(());
            }
            move || {
                drop(listener);
                if let Some(dialog) = dialog {
                    dialog.close();
                }
                if let Some(previous) = previous {
                    let _ = previous.focus();
                }
            }
        });
    }
    let save = props
        .on_choose
        .reform(|event: MouseEvent| (SessionExitIntent::Suspend, event));
    let finish = props
        .on_choose
        .reform(|event: MouseEvent| (SessionExitIntent::Finish, event));
    let discard = props
        .on_choose
        .reform(|event: MouseEvent| (SessionExitIntent::Discard, event));
    let on_cancel = props.on_cancel.reform(|_: MouseEvent| ());
    let action = "grid min-h-14 place-items-center rounded-lg border border-line hover:bg-raised focus-visible:outline-2 focus-visible:outline-accent disabled:opacity-40";
    let finish_label = if props.can_finish {
        "Finish session and show results"
    } else {
        "Early finish requires an endless session with completed exercises"
    };
    let surface = html! {
        <dialog
            ref={panel}
            aria-modal="true"
            aria-label="Leave practice?"
            data-practice-finish-confirmation=""
            class="fixed inset-0 m-auto w-[min(24rem,90vw)] rounded-xl border border-line bg-surface p-5 text-ink shadow-xl backdrop:bg-black/65"
        >
            <header class="mb-4 flex items-center gap-2">
                <Icon
                    data={IconData::LUCIDE_LOG_OUT}
                    width="22px"
                    height="22px"
                />
                <h2 class="flex-1 text-lg font-semibold">{"Leave practice?"}</h2>
                <IconButton
                    node_ref={cancel}
                    on_click={on_cancel}
                    title="Cancel"
                    label="Cancel"
                    class="grid size-9 place-items-center rounded-lg border border-line focus-visible:outline-2 focus-visible:outline-accent"
                    icon={IconData::LUCIDE_X}
                    width="19px"
                    height="19px"
                />
            </header>
            <div class="grid grid-cols-3 gap-2">
                <IconButton
                    on_click={save}
                    title="Save and leave; resume later"
                    label="Save and leave; resume later"
                    class="grid min-h-14 place-items-center rounded-lg bg-brand-action text-white focus-visible:outline-2 focus-visible:outline-accent"
                    data={DataAttributes::default().with("data-practice-leave", "")}
                    icon={IconData::LUCIDE_SAVE}
                    width="24px"
                    height="24px"
                />
                <IconButton
                    on_click={finish}
                    title={finish_label}
                    label={finish_label}
                    disabled={!props.can_finish}
                    class={action}
                    data={DataAttributes::default().with("data-practice-finish-endless", "")}
                    icon={IconData::LUCIDE_SQUARE}
                    width="24px"
                    height="24px"
                />
                <IconButton
                    on_click={discard}
                    title="Discard unfinished session; completed learning history is kept"
                    label="Discard unfinished session; completed learning history is kept"
                    class={classes!(action, "text-danger")}
                    data={DataAttributes::default().with("data-practice-discard", "")}
                    icon={IconData::LUCIDE_TRASH_2}
                    width="24px"
                    height="24px"
                />
            </div>
        </dialog>
    };
    match document.body() {
        Some(body) => create_portal(surface, body.into()),
        None => surface,
    }
}
