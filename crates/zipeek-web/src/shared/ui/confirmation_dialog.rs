use crate::app::{StageAnimation, StageAnimator};
use crate::platform::browser::{use_browser_document, use_browser_window};
use crate::platform::performance_clock::use_performance_clock;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::HtmlElement;
use yew::create_portal;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_ui::icon_control::{MODAL_ICON_DESTRUCTIVE_CLASS, MODAL_ICON_SECONDARY_CLASS};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Decision {
    Cancel,
    Confirm,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum ConfirmationActionPresentation {
    #[default]
    Labelled,
    Icons,
    Simulation,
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
    let simulation = props.action_presentation == ConfirmationActionPresentation::Simulation;
    let icon_actions = props.action_presentation != ConfirmationActionPresentation::Labelled;
    let panel_width = if simulation {
        "w-full max-w-xl"
    } else {
        "w-full max-w-md"
    };
    let panel_class = if simulation {
        "space-y-4 rounded-2xl border border-line bg-canvas p-5 text-ink shadow-2xl focus:outline-none sm:p-6"
    } else {
        "space-y-4 rounded-2xl border border-line bg-surface p-5 text-ink shadow-2xl focus:outline-none"
    };
    let confirm_icon = if simulation {
        IconData::LUCIDE_GAMEPAD_2
    } else {
        IconData::LUCIDE_TRASH_2
    };
    let cancel_class = if icon_actions {
        MODAL_ICON_SECONDARY_CLASS
    } else {
        "min-h-9 rounded-lg border border-line px-4 text-sm hover:bg-raised focus-visible:outline-2 focus-visible:outline-accent disabled:opacity-50"
    };
    let confirm_class = if simulation {
        "inline-flex size-10 items-center justify-center rounded-lg bg-brand-action text-white hover:bg-brand-hover cursor-theme-pointer focus-visible:outline-2 focus-visible:outline-accent disabled:opacity-50"
    } else if icon_actions {
        MODAL_ICON_DESTRUCTIVE_CLASS
    } else {
        "inline-flex min-h-9 items-center gap-2 rounded-lg bg-brand-action px-4 text-sm font-semibold text-white focus-visible:outline-2 focus-visible:outline-accent disabled:opacity-50"
    };
    let surface = html! {
        <div class="fixed inset-0 z-[200] grid place-items-center overflow-y-auto bg-black/65 p-4" role="presentation">
            <div ref={motion} data-stage-motion="" class={panel_width}>
                    <section ref={panel} tabindex="-1" role="alertdialog" aria-modal="true" aria-label={props.title.clone()} aria-describedby="confirmation-dialog-description" aria-busy={(props.busy || closing).to_string()} {onkeydown} class={panel_class}>
                        <div class="flex items-center gap-3">
                            if simulation {
                                <span class="grid size-11 shrink-0 place-items-center rounded-xl bg-accent/10 text-accent"><Icon data={IconData::LUCIDE_GAMEPAD_2} width="24px" height="24px" /></span>
                            } else {
                                <Icon data={IconData::LUCIDE_ALERT_TRIANGLE} width="22px" height="22px"/>
                            }
                            <h2 class="text-lg font-semibold">{props.title.clone()}</h2>
                        </div>
                        <div id="confirmation-dialog-description" class="space-y-4 text-sm leading-relaxed text-muted">
                            <p>{props.description.clone()}</p>
                            {props.children.clone()}
                        </div>
                        <div class="flex justify-end gap-2 border-t border-line pt-4">
                            <button ref={cancel} type="button" data-cancel-action={props.cancel_test_id.clone().unwrap_or_else(|| AttrValue::from("confirmation"))} onclick={on_cancel} disabled={props.busy || closing} class={cancel_class} title="Cancel" aria-label="Cancel">
                                if icon_actions { <Icon data={IconData::LUCIDE_X} width="19px" height="19px"/> } else { {"Cancel"} }
                            </button>
                            <button ref={confirm} type="button" onclick={on_confirm} disabled={props.busy || closing} data-confirm-action={props.confirm_test_id.clone()} class={confirm_class} title={props.confirm_label.clone()} aria-label={props.confirm_label.clone()}>
                                <Icon data={confirm_icon} width="19px" height="19px"/>
                                if !icon_actions { {if props.busy { AttrValue::from("Working...") } else { props.confirm_label.clone() }} }
                            </button>
                        </div>
                    </section>
            </div>
        </div>
    };
    match cap_document.body() {
        Some(body) => create_portal(surface, body.into()),
        None => surface,
    }
}
