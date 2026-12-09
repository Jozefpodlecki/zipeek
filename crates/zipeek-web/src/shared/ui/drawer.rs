use crate::platform::browser::use_browser_document;
use crate::shared::notifications::use_notification_service;
use gloo::events::EventListener;
use wasm_bindgen::JsCast;
use web_sys::{HtmlDialogElement, HtmlElement};
use yew::create_portal;
use yew::prelude::*;
use yew_icons::{Icon, IconData};

#[derive(Properties, PartialEq)]
pub struct DrawerProps {
    pub title: AttrValue,
    pub on_close: Callback<()>,
    pub children: Children,
    #[prop_or_default]
    pub wide: bool,
    #[prop_or_default]
    pub title_suffix: Html,
    #[prop_or_default]
    pub header_actions: Html,
    #[prop_or_default]
    pub independent_content_scroll: bool,
}

#[function_component(Drawer)]
pub fn drawer(props: &DrawerProps) -> Html {
    let document = use_browser_document();
    let notifications = use_notification_service();
    let panel = use_node_ref();
    let close = use_node_ref();
    {
        let document = document.clone();
        let panel = panel.clone();
        let close = close.clone();
        let on_close = props.on_close.clone();
        use_effect_with((), move |_| {
            let previous = document
                .active_element()
                .and_then(|element| element.dyn_into::<HtmlElement>().ok());
            let dialog = panel.cast::<HtmlDialogElement>();
            let listener = dialog.as_ref().and_then(|dialog| {
                let on_close = on_close.clone();
                let listener = EventListener::new(dialog, "close", move |_| on_close.emit(()));
                if let Err(error) = dialog.show_modal() {
                    log::error!("Cannot open contextual drawer: {error:?}");
                    return None;
                }
                if let Some(button) = close.cast::<HtmlElement>() {
                    let _ = button.focus();
                }
                Some(listener)
            });
            if listener.is_none() {
                notifications.error("Could not open the contextual drawer");
                on_close.emit(());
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
    let on_close = props.on_close.reform(|_: MouseEvent| ());
    let surface = html! {
        <dialog
            ref={panel}
            aria-modal="true"
            aria-label={props.title.clone()}
            class={classes!("fixed", "inset-y-0", "left-auto", "right-0", "m-0", "h-dvh", "max-h-none", "w-full", "max-w-full", "overflow-hidden", "border-l", "border-line", "bg-canvas", "p-0", "text-ink", "shadow-xl", "backdrop:bg-black/45", if props.wide { "lg:w-[75vw]" } else { "sm:w-[min(38rem,100vw)]" })}
            data-context-drawer=""
        >
            <div class="flex h-full min-h-0 flex-col">
                <header class="flex shrink-0 items-center justify-between gap-3 border-b border-line px-4 py-3">
                    <h3 class="flex min-w-0 items-center gap-2 font-semibold">{props.title.clone()}{props.title_suffix.clone()}</h3>
                    <div class="flex shrink-0 items-center gap-1">
                    {props.header_actions.clone()}
                    <button
                        ref={close}
                        type="button"
                        onclick={on_close}
                        aria-label="Close"
                        title="Close"
                        class="grid size-10 place-items-center rounded-md cursor-theme-pointer hover:bg-raised focus-visible:outline-2 focus-visible:outline-accent"
                    >
                        <Icon data={IconData::LUCIDE_X} width="20px" height="20px" />
                    </button>
                    </div>
                </header>
                <div class={classes!("min-h-0", "flex-1", "overscroll-contain", if props.independent_content_scroll { classes!("overflow-hidden", "flex", "flex-col") } else { classes!("overflow-y-auto", "p-4") })}>
                    {for props.children.iter()}
                </div>
            </div>
        </dialog>
    };
    match document.body() {
        Some(body) => create_portal(surface, body.into()),
        None => surface,
    }
}
