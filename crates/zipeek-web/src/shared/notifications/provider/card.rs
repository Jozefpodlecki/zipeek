use wasm_bindgen::JsCast;
use web_sys::Node;
use yew::prelude::*;
use yew_icons::{Icon, IconData};

use super::{
    receipt::ReceiptActions,
    state::{Action, Entry, NotificationKind, Phase},
    timer::use_notification_timer,
};

#[derive(Properties, PartialEq)]
pub struct CardProps {
    pub entry: Entry,
    pub on_action: Callback<Action>,
}

#[function_component(NotificationCard)]
pub fn notification_card(props: &CardProps) -> Html {
    let hovered = use_state_eq(|| false);
    let focused = use_state_eq(|| false);
    let entry = &props.entry;
    let notification = &entry.notification;
    let phase = entry.phase;
    use_notification_timer(
        entry.id,
        phase,
        notification.lifetime,
        *hovered || *focused,
        props.on_action.clone(),
    );
    let onmouseenter = {
        let hovered = hovered.clone();
        Callback::from(move |_: MouseEvent| hovered.set(true))
    };
    let onmouseleave = {
        let hovered = hovered.clone();
        Callback::from(move |_: MouseEvent| hovered.set(false))
    };
    let onfocusin = {
        let focused = focused.clone();
        Callback::from(move |_: FocusEvent| focused.set(true))
    };
    let onfocusout = {
        let focused = focused.clone();
        Callback::from(move |event: FocusEvent| {
            let inside = event
                .current_target()
                .and_then(|target| target.dyn_into::<Node>().ok())
                .zip(
                    event
                        .related_target()
                        .and_then(|target| target.dyn_into::<Node>().ok()),
                )
                .is_some_and(|(parent, child)| parent.contains(Some(&child)));
            if !inside {
                focused.set(false);
            }
        })
    };
    let dismiss = {
        let dispatch = props.on_action.clone();
        let id = entry.id;
        Callback::from(move |_: MouseEvent| dispatch.emit(Action::Dismiss(id)))
    };
    let animation = match phase {
        Phase::Entering => "grid-rows-[0fr] opacity-0 translate-y-2 motion-reduce:translate-y-0",
        Phase::Visible => "grid-rows-[1fr] opacity-100 translate-y-0",
        Phase::Exiting => "grid-rows-[0fr] opacity-0 translate-y-1 motion-reduce:translate-y-0",
    };
    let duration = if phase == Phase::Exiting {
        "duration-[140ms]"
    } else {
        "duration-[180ms]"
    };
    let card_classes = classes!(
        "grid",
        "shrink-0",
        "transition-[grid-template-rows,opacity,translate]",
        "ease-out",
        "motion-reduce:transition-none",
        duration,
        animation,
    );
    let icon_classes = if notification.kind == NotificationKind::Progress {
        "mt-0.5 shrink-0 text-accent animate-spin motion-reduce:animate-none"
    } else {
        "mt-0.5 shrink-0 text-accent"
    };
    let role = if notification.kind == NotificationKind::Error {
        "alert"
    } else {
        "status"
    };
    html! {
        <div class={card_classes}>
            <div class="min-h-0 overflow-hidden">
                <article
                    data-component="app-toast"
                    role={role}
                    class="pointer-events-auto my-1 flex items-start gap-2.5 rounded-xl border border-line bg-surface p-3 text-sm shadow-xl"
                    {onmouseenter}
                    {onmouseleave}
                    {onfocusin}
                    {onfocusout}
                >
                    <Icon
                        data={notification.kind.icon()}
                        width="18"
                        height="18"
                        class={icon_classes}
                    />
                    <div class="min-w-0 flex-1">
                        <div class="break-words font-semibold text-ink">{&notification.title}</div>
                        if let Some(message) = &notification.message {
                            <p class="mt-1 break-words text-xs text-muted">{message}</p>
                        }
                        if let Some(receipt) = &notification.receipt {
                            <ReceiptActions receipt={receipt.clone()} />
                        }
                    </div>
                    <button
                        type="button"
                        title="Dismiss notification"
                        aria-label="Dismiss notification"
                        onclick={dismiss}
                        class="grid size-7 shrink-0 place-items-center rounded text-muted hover:bg-raised focus-visible:outline-2 focus-visible:outline-accent"
                    >
                        <Icon data={IconData::LUCIDE_X} width="14" height="14" />
                    </button>
                </article>
            </div>
        </div>
    }
}
