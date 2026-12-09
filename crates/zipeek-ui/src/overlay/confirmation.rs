use crate::button::{Button, ButtonVariant};
use crate::typography::Typography;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use crate::attributes::DataAttributes;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum ConfirmationActionPresentation {
    #[default]
    Labelled,
    Icons,
    Simulation,
}

#[derive(Properties, PartialEq)]
pub struct ConfirmationSurfaceProps {
    pub title: AttrValue,
    pub description: AttrValue,
    pub confirm_label: AttrValue,
    pub children: Children,
    pub action_presentation: ConfirmationActionPresentation,
    pub on_cancel: Callback<MouseEvent>,
    pub on_confirm: Callback<MouseEvent>,
    pub on_keydown: Callback<KeyboardEvent>,
    pub busy: bool,
    pub closing: bool,
    pub confirm_test_id: Option<AttrValue>,
    pub cancel_test_id: Option<AttrValue>,
    pub panel: NodeRef,
    pub motion: NodeRef,
    pub cancel: NodeRef,
    pub confirm: NodeRef,
}

#[function_component(ConfirmationSurface)]
pub fn confirmation_surface(props: &ConfirmationSurfaceProps) -> Html {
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
        ButtonVariant::ModalSecondary.class()
    } else {
        "min-h-9 rounded-lg border border-line px-4 text-sm hover:bg-raised focus-visible:outline-2 focus-visible:outline-accent disabled:opacity-50"
    };
    let confirm_class = if simulation {
        "inline-flex size-10 items-center justify-center rounded-lg bg-brand-action text-white hover:bg-brand-hover cursor-theme-pointer focus-visible:outline-2 focus-visible:outline-accent disabled:opacity-50"
    } else if icon_actions {
        ButtonVariant::ModalDestructive.class()
    } else {
        "inline-flex min-h-9 items-center gap-2 rounded-lg bg-brand-action px-4 text-sm font-semibold text-white focus-visible:outline-2 focus-visible:outline-accent disabled:opacity-50"
    };
    html! {
        <div class="fixed inset-0 z-[200] grid place-items-center overflow-y-auto bg-black/65 p-4" role="presentation">
            <div ref={props.motion.clone()} data-stage-motion="" class={panel_width}>
                    <section ref={props.panel.clone()} tabindex="-1" role="alertdialog" aria-modal="true" aria-label={props.title.clone()} aria-describedby="confirmation-dialog-description" aria-busy={(props.busy || props.closing).to_string()} onkeydown={props.on_keydown.clone()} class={panel_class}>
                        <div class="flex items-center gap-3">
                            if simulation {
                                <span class="grid size-11 shrink-0 place-items-center rounded-xl bg-accent/10 text-accent"><Icon data={IconData::LUCIDE_GAMEPAD_2} width="24px" height="24px" /></span>
                            } else {
                                <Icon data={IconData::LUCIDE_ALERT_TRIANGLE} width="22px" height="22px"/>
                            }
                            <h2 class={Typography::SectionTitle.class()}>{props.title.clone()}</h2>
                        </div>
                        <div id="confirmation-dialog-description" class="space-y-4 text-sm leading-relaxed text-muted">
                            <p>{props.description.clone()}</p>
                            {props.children.clone()}
                        </div>
                        <div class="flex justify-end gap-2 border-t border-line pt-4">
                            <Button node_ref={props.cancel.clone()} data={DataAttributes::default().with("data-cancel-action", props.cancel_test_id.clone().unwrap_or_else(|| AttrValue::from("confirmation")))} on_click={props.on_cancel.clone()} disabled={props.busy || props.closing} class={cancel_class} title="Cancel" label="Cancel">
                                if icon_actions { <Icon data={IconData::LUCIDE_X} width="19px" height="19px"/> } else { {"Cancel"} }
                            </Button>
                            <Button node_ref={props.confirm.clone()} on_click={props.on_confirm.clone()} disabled={props.busy || props.closing} data={DataAttributes::default().with("data-confirm-action", props.confirm_test_id.clone())} class={confirm_class} title={props.confirm_label.clone()} label={props.confirm_label.clone()}>
                                <Icon data={confirm_icon} width="19px" height="19px"/>
                                if !icon_actions { {if props.busy { AttrValue::from("Working...") } else { props.confirm_label.clone() }} }
                            </Button>
                        </div>
                    </section>
            </div>
        </div>
    }
}
