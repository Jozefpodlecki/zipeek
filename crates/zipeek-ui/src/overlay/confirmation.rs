use std::sync::atomic::{AtomicUsize, Ordering};
use super::modal::*;
use crate::attributes::DataAttributes;
use crate::button::*;
use crate::typography::Typography;
use web_sys::HtmlElement;
use yew::prelude::*;
use yew_icons::{Icon, IconData};

static NEXT_CONFIRMATION: AtomicUsize = AtomicUsize::new(1);

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum ConfirmationActionPresentation {
    #[default]
    Labelled,
    Icons,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum ConfirmationIntent {
    #[default]
    Neutral,
    Destructive,
}

#[derive(Properties, PartialEq)]
pub struct ConfirmationSurfaceProps {
    pub title: AttrValue,
    pub description: AttrValue,
    pub confirm_label: AttrValue,
    pub children: Children,
    pub action_presentation: ConfirmationActionPresentation,
    pub intent: ConfirmationIntent,
    pub state: OverlayState,
    pub on_cancel: Callback<()>,
    pub on_confirm: Callback<()>,
    pub on_failure: Callback<ModalFailure>,
    #[prop_or_default]
    pub wide: bool,
    #[prop_or_default]
    pub icon: Option<IconData>,
    #[prop_or_default]
    pub confirm_icon: Option<IconData>,
    #[prop_or_default]
    pub confirm_test_id: Option<AttrValue>,
    #[prop_or_default]
    pub cancel_test_id: Option<AttrValue>,
    #[prop_or_default]
    pub motion: NodeRef,
}

#[function_component(ConfirmationSurface)]
pub fn confirmation_surface(props: &ConfirmationSurfaceProps) -> Html {
    let dialog = use_node_ref();
    let panel = use_node_ref();
    let cancel = use_node_ref();
    let instance = use_state(|| NEXT_CONFIRMATION.fetch_add(1, Ordering::Relaxed));
    let description_id = format!("confirmation-description-{}", *instance);
    let title_id = format!("confirmation-title-{}", *instance);
    let blocked = props.state.blocked();
    let on_cancel = { let callback = props.on_cancel.clone(); Callback::from(move |()| { if !blocked { callback.emit(()); } }) };
    use_modal_dialog(dialog.clone(), cancel.clone(), on_cancel.clone(), props.on_failure.clone());
    {
        let panel = panel.clone();
        let cancel = cancel.clone();
        use_effect_with(blocked, move |blocked| {
            let target = if *blocked { &panel } else { &cancel };
            if let Some(element) = target.cast::<HtmlElement>() { let _ = element.focus(); }
        });
    }
    let icon_actions = props.action_presentation == ConfirmationActionPresentation::Icons;
    let destructive = props.intent == ConfirmationIntent::Destructive;
    let confirm_icon = props.confirm_icon.unwrap_or(if destructive { IconData::LUCIDE_TRASH_2 } else { IconData::LUCIDE_CHECK });
    let cancel_class = if icon_actions { ButtonVariant::ModalSecondary.class() } else { "min-h-10 rounded-lg border border-line px-4 text-sm hover:bg-raised focus-visible:outline-2 focus-visible:outline-accent disabled:opacity-50" };
    let confirm_class = classes!("inline-flex", "min-h-10", "items-center", "justify-center", "gap-2", "rounded-lg", "text-sm", "font-semibold", "text-white", "focus-visible:outline-2", "focus-visible:outline-accent", "disabled:opacity-50",
        if destructive { "bg-red-700 hover:bg-red-800" } else { "bg-brand-action hover:bg-brand-hover" },
        if icon_actions { "size-10 max-sm:size-12" } else { "px-4" });
    html! {
        <dialog
            ref={dialog}
            role="alertdialog"
            aria-modal="true"
            aria-labelledby={title_id.clone()}
            aria-describedby={description_id.clone()}
            aria-busy={blocked.to_string()}
            data-ui="confirmation"
            data-state={props.state.name()}
            data-intent={if destructive { "destructive" } else { "neutral" }}
            data-variant={if props.wide { "wide" } else { "standard" }}
            class="fixed inset-0 m-auto max-h-[calc(100dvh_-_2rem)] w-[calc(100%_-_2rem)] max-w-md overflow-y-auto overscroll-contain border-0 bg-transparent p-0 text-ink backdrop:bg-black/65 data-[variant=wide]:max-w-xl"
        >
            <div
                ref={props.motion.clone()}
                data-stage-motion=""
                class="w-full"
            >
                <section
                    ref={panel}
                    tabindex="-1"
                    data-part="panel"
                    class="space-y-4 rounded-2xl border border-line bg-surface p-5 shadow-2xl focus:outline-none sm:p-6"
                >
                    <div class="flex items-center gap-3">
                        <Icon
                            data={props.icon.unwrap_or(IconData::LUCIDE_ALERT_TRIANGLE)}
                            width="22px"
                            height="22px"
                        />
                        <h2
                            id={title_id}
                            class={Typography::SectionTitle.class()}
                        >
                            {props.title.clone()}
                        </h2>
                    </div>
                    <div
                        id={description_id}
                        class="space-y-4 text-sm leading-relaxed text-muted"
                    >
                        <p>{props.description.clone()}</p>
                        if !props.children.is_empty() { <div class="space-y-4" inert={blocked}>{props.children.clone()}</div> }
                    </div>
                    <div
                        data-part="actions"
                        class="flex flex-wrap justify-end gap-2 border-t border-line pt-4"
                    >
                        <Button
                            node_ref={cancel}
                            data={DataAttributes::default().with("data-cancel-action", props.cancel_test_id.clone().unwrap_or_else(|| AttrValue::from("confirmation")))}
                            on_click={on_cancel.reform(|_: MouseEvent| ())}
                            disabled={blocked}
                            class={classes!(cancel_class, "max-sm:min-h-12")}
                            title="Cancel"
                            label="Cancel"
                        >
                            if icon_actions { <Icon data={IconData::LUCIDE_X} width="19px" height="19px"/> } else { {"Cancel"} }
                        </Button>
                        <Button
                            on_click={props.on_confirm.reform(|_: MouseEvent| ())}
                            disabled={blocked}
                            data={DataAttributes::default().with("data-confirm-action", props.confirm_test_id.clone())}
                            class={classes!(confirm_class, "max-sm:min-h-12")}
                            title={props.confirm_label.clone()}
                            label={props.confirm_label.clone()}
                        >
                            <Icon
                                data={confirm_icon}
                                width="19px"
                                height="19px"
                            />
                            if !icon_actions { {props.confirm_label.clone()} }
                        </Button>
                    </div>
                    if props.state == OverlayState::Pending {
                        <p
                            role="status"
                            class="text-sm text-muted"
                        >{"Working..."}</p>
                    }
                </section>
            </div>
        </dialog>
    }
}
