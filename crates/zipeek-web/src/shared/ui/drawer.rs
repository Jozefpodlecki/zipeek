use super::overlay_transition::{OverlayDecision, use_overlay_transition};
use crate::platform::browser::use_browser_document;
use zipeek_plugin_web::contexts::notifications::use_notification_service;
use yew::create_portal;
use yew::prelude::*;
use zipeek_ui::overlay::{DrawerScroll, DrawerSurface, DrawerWidth, ModalFailure};

#[derive(Properties, PartialEq)]
pub struct DrawerProps {
    pub title: AttrValue,
    pub on_close: Callback<()>,
    pub children: Children,
    #[prop_or_default]
    pub width: DrawerWidth,
    #[prop_or_default]
    pub title_suffix: Html,
    #[prop_or_default]
    pub header_actions: Html,
    #[prop_or_default]
    pub scroll: DrawerScroll,
}

#[function_component(Drawer)]
pub fn drawer(props: &DrawerProps) -> Html {
    let document = use_browser_document();
    let notifications = use_notification_service();
    let transition = use_overlay_transition(false, props.on_close.reform(|_: OverlayDecision| ()));
    let on_close = transition.request.reform(|()| OverlayDecision::Dismiss);
    let on_failure = {
        let close = props.on_close.clone();
        Callback::from(move |failure: ModalFailure| {
            notifications.error(match failure {
                ModalFailure::Unavailable => "Could not open the contextual drawer",
                ModalFailure::ClosedUnexpectedly => "The contextual drawer closed unexpectedly",
            });
            close.emit(());
        })
    };
    let surface = html! {
        <DrawerSurface title={props.title.clone()} {on_close} {on_failure}
            width={props.width} scroll={props.scroll} state={transition.state} motion={transition.motion}
            title_suffix={props.title_suffix.clone()} header_actions={props.header_actions.clone()}>
            {for props.children.iter()}
        </DrawerSurface>
    };
    match document.body() {
        Some(body) => create_portal(surface, body.into()),
        None => surface,
    }
}
