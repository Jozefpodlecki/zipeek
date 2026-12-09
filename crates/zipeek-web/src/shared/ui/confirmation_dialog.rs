use crate::app::{StageAnimation, StageAnimator};
use crate::platform::browser::{use_browser_document, use_browser_window};
use crate::platform::performance_clock::use_performance_clock;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::HtmlElement;
use yew::create_portal;
use yew::prelude::*;
use zipeek_ui::overlay::{ConfirmationActionPresentation, ConfirmationSurface};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Decision {
    Cancel,
    Confirm,
}

#[derive(Properties, PartialEq)]
pub struct ConfirmationDialogProps {
    pub title: AttrValue,
    pub description: AttrValue,
    pub confirm_label: AttrValue,
    #[prop_or_default]
    pub children: Children,
    #[prop_or_default]
    pub action_presentation: ConfirmationActionPresentation,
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
    let cap_document = use_browser_document();
    let cap_window = use_browser_window();
    let cancel = use_node_ref();
    let confirm = use_node_ref();
    let panel = use_node_ref();
    let motion = use_node_ref();
    let clock = use_performance_clock();
    let decision = use_state_eq(|| None::<Decision>);
    let requested = use_mut_ref(|| false);
    let closing = decision.is_some();
    {
        let motion = motion.clone();
        let window = cap_window.clone();
        let on_cancel = props.on_cancel.clone();
        let on_confirm = props.on_confirm.clone();
        use_effect_with(*decision, move |decision| {
            let animator = StageAnimator::new(clock, motion, window);
            let handle = match decision {
                None => animator.play(StageAnimation::Entrance, 0.18, None, None),
                Some(Decision::Cancel) => animator.play(
                    StageAnimation::Exit,
                    0.14,
                    None,
                    Some(Box::new(move || on_cancel.emit(()))),
                ),
                Some(Decision::Confirm) => animator.play(
                    StageAnimation::Exit,
                    0.14,
                    None,
                    Some(Box::new(move || on_confirm.emit(()))),
                ),
            };
            move || drop(handle)
        });
    }
    let request = {
        let decision = decision.clone();
        let busy = props.busy;
        let requested = requested.clone();
        Callback::from(move |value: Decision| {
            if busy || *requested.borrow() {
                return;
            }
            *requested.borrow_mut() = true;
            decision.set(Some(value));
        })
    };
    {
        let document = cap_document.clone();
        let cancel = cancel.clone();
        use_effect_with((), move |_| {
            let previous = document
                .active_element()
                .and_then(|element| element.dyn_into::<HtmlElement>().ok());
            let root = document.get_element_by_id("root");
            let already_inert = root
                .as_ref()
                .is_some_and(|element| element.has_attribute("inert"));
            if let Some(element) = &root {
                let _ = element.set_attribute("inert", "");
            }
            if let Some(button) = cancel.cast::<HtmlElement>() {
                let _ = button.focus();
            }
            move || {
                if !already_inert {
                    if let Some(element) = root {
                        let _ = element.remove_attribute("inert");
                    }
                }
                if let Some(element) = previous {
                    let _ = element.focus();
                }
            }
        });
    }
    {
        let panel = panel.clone();
        use_effect_with(props.busy || closing, move |busy| {
            if *busy {
                if let Some(element) = panel.cast::<HtmlElement>() {
                    let _ = element.focus();
                }
            }
        });
    }
    let onkeydown = {
        let cancel = cancel.clone();
        let confirm = confirm.clone();
        let document = cap_document.clone();
        let request = request.clone();
        let busy = props.busy || closing;
        Callback::from(move |event: KeyboardEvent| {
            if event.key() == "Escape" && !busy {
                event.prevent_default();
                event.stop_propagation();
                request.emit(Decision::Cancel);
            }
            if event.key() != "Tab" {
                return;
            }
            if busy {
                event.prevent_default();
                return;
            }
            let (Some(first), Some(last)) =
                (cancel.cast::<HtmlElement>(), confirm.cast::<HtmlElement>())
            else {
                return;
            };
            let current = document.active_element().map(JsValue::from);
            if event.shift_key() && current.as_ref() == Some(&JsValue::from(first.clone())) {
                event.prevent_default();
                let _ = last.focus();
            } else if !event.shift_key() && current.as_ref() == Some(&JsValue::from(last.clone())) {
                event.prevent_default();
                let _ = first.focus();
            }
        })
    };
    let on_cancel = request.reform(|_: MouseEvent| Decision::Cancel);
    let on_confirm = request.reform(|_: MouseEvent| Decision::Confirm);
    let surface = html! {
        <ConfirmationSurface title={props.title.clone()} description={props.description.clone()}
            confirm_label={props.confirm_label.clone()} action_presentation={props.action_presentation}
            {on_cancel} {on_confirm} on_keydown={onkeydown} busy={props.busy} {closing}
            confirm_test_id={props.confirm_test_id.clone()} cancel_test_id={props.cancel_test_id.clone()}
            {panel} {motion} {cancel} {confirm}>
            {for props.children.iter()}
        </ConfirmationSurface>
    };
    match cap_document.body() {
        Some(body) => create_portal(surface, body.into()),
        None => surface,
    }
}
