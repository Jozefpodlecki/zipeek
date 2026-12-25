use super::overlay_transition::*;
use crate::platform::browser::use_browser_document;
use zipeek_plugin_web::contexts::notifications::use_notification_service;
use yew::create_portal;
use yew::prelude::*;
use yew_icons::IconData;
use zipeek_ui::overlay::*;

#[derive(Properties, PartialEq)]
pub struct ConfirmationDialogProps {
    pub title: AttrValue,
    pub description: AttrValue,
    pub confirm_label: AttrValue,
    #[prop_or_default]
    pub children: Children,
    #[prop_or_default]
    pub action_presentation: ConfirmationActionPresentation,
    #[prop_or_default]
    pub intent: ConfirmationIntent,
    #[prop_or_default]
    pub wide: bool,
    #[prop_or_default]
    pub icon: Option<IconData>,
    #[prop_or_default]
    pub confirm_icon: Option<IconData>,
    pub on_cancel: Callback<()>,
    pub on_confirm: Callback<()>,
    #[prop_or_default]
    pub busy: bool,
    #[prop_or_default]
    pub confirm_test_id: Option<AttrValue>,
    #[prop_or_default]
    pub cancel_test_id: Option<AttrValue>,
}

#[function_component(ConfirmationDialog)]
pub fn confirmation_dialog(props: &ConfirmationDialogProps) -> Html {
    let document = use_browser_document();
    let notifications = use_notification_service();
    let on_decision = {
        let cancel = props.on_cancel.clone();
        let confirm = props.on_confirm.clone();
        Callback::from(move |decision: OverlayDecision| match decision {
            OverlayDecision::Dismiss => cancel.emit(()),
            OverlayDecision::Confirm => confirm.emit(()),
        })
    };
    let transition = use_overlay_transition(props.busy, on_decision);
    let on_cancel = transition.request.reform(|()| OverlayDecision::Dismiss);
    let on_confirm = transition.request.reform(|()| OverlayDecision::Confirm);
    let on_failure = {
        let cancel = props.on_cancel.clone();
        Callback::from(move |failure: ModalFailure| {
            notifications.error(match failure {
                ModalFailure::Unavailable => "Could not open the confirmation dialog",
                ModalFailure::ClosedUnexpectedly => "The confirmation dialog closed unexpectedly",
            });
            cancel.emit(());
        })
    };
    let surface = html! {
        <ConfirmationSurface
            title={props.title.clone()}
            description={props.description.clone()}
            confirm_label={props.confirm_label.clone()}
            action_presentation={props.action_presentation}
            intent={props.intent}
            wide={props.wide}
            icon={props.icon}
            confirm_icon={props.confirm_icon}
            {on_cancel}
            {on_confirm}
            {on_failure}
            state={transition.state}
            motion={transition.motion}
            confirm_test_id={props.confirm_test_id.clone()}
            cancel_test_id={props.cancel_test_id.clone()}
        >
            {for props.children.iter()}
        </ConfirmationSurface>
    };
    match document.body() {
        Some(body) => create_portal(surface, body.into()),
        None => surface,
    }
}
