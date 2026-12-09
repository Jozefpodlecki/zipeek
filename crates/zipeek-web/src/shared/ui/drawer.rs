use crate::platform::browser::use_browser_document;
use crate::shared::notifications::use_notification_service;
use gloo::events::EventListener;
use wasm_bindgen::JsCast;
use web_sys::{HtmlDialogElement, HtmlElement};
use yew::create_portal;
use yew::prelude::*;
use zipeek_ui::overlay::DrawerSurface;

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
        <DrawerSurface {panel} {close} title={props.title.clone()} {on_close} wide={props.wide}
            title_suffix={props.title_suffix.clone()} header_actions={props.header_actions.clone()}
            independent_content_scroll={props.independent_content_scroll}>
            {for props.children.iter()}
        </DrawerSurface>
    };
    match document.body() {
        Some(body) => create_portal(surface, body.into()),
        None => surface,
    }
}
