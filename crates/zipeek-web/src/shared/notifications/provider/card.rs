use crate::platform::browser::use_browser_navigator;
use crate::platform::service_hooks::use_native_file_export;
use gloo::timers::callback::Timeout;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;
use web_sys::Node;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_browser::clipboard::copy_hanzi;

use super::{NotificationService, state::{Action, Entry, NotificationKind, NotificationLifetime, Phase}};

#[derive(Properties, PartialEq)]
pub(super) struct CardProps {
    pub entry: Entry,
    pub on_action: Callback<Action>,
}

#[function_component(NotificationCard)]
pub(super) fn notification_card(props: &CardProps) -> Html {
    let cap_native_file_export = use_native_file_export();
    let cap_navigator = use_browser_navigator();
    let service = use_context::<NotificationService>();
    let hovered = use_state_eq(|| false);
    let focused = use_state_eq(|| false);
    let entry = &props.entry;
    let remaining = use_mut_ref(|| match entry.notification.lifetime {
        NotificationLifetime::Timed(ms) => Some(ms),
        NotificationLifetime::Persistent => None,
    });
    let phase = entry.phase;
    let paused = *hovered || *focused;
    {
        let dispatch = props.on_action.clone();
        let id = entry.id;
        let remaining = remaining.clone();
        use_effect_with((phase, paused), move |(phase, paused)| {
            let phase = *phase;
            let started = js_sys::Date::now();
            let duration = match phase {
                Phase::Entering => Some(32),
                Phase::Exiting => Some(150),
                Phase::Visible if !paused => *remaining.borrow(),
                Phase::Visible => None,
            };
            let timer = duration.map(|duration| {
                Timeout::new(duration, move || dispatch.emit(match phase {
                    Phase::Entering => Action::Show(id),
                    Phase::Visible => Action::Dismiss(id),
                    Phase::Exiting => Action::Remove(id),
                }))
            });
            move || {
                if phase == Phase::Visible && duration.is_some() {
                    let elapsed = (js_sys::Date::now() - started).max(0.0) as u32;
                    let mut remaining = remaining.borrow_mut();
                    *remaining = (*remaining).map(|ms| ms.saturating_sub(elapsed));
                }
                drop(timer);
            }
        });
    }
    let onmouseenter = { let hovered = hovered.clone(); Callback::from(move |_: MouseEvent| hovered.set(true)) };
    let onmouseleave = { let hovered = hovered.clone(); Callback::from(move |_: MouseEvent| hovered.set(false)) };
    let onfocusin = { let focused = focused.clone(); Callback::from(move |_: FocusEvent| focused.set(true)) };
    let onfocusout = { let focused = focused.clone(); Callback::from(move |event: FocusEvent| {
        let inside = event.current_target().and_then(|target| target.dyn_into::<Node>().ok())
            .zip(event.related_target().and_then(|target| target.dyn_into::<Node>().ok()))
            .is_some_and(|(parent, child)| parent.contains(Some(&child)));
        if !inside { focused.set(false); }
    }) };
    let dismiss = {
        let dispatch = props.on_action.clone();
        let id = entry.id;
        Callback::from(move |_: MouseEvent| dispatch.emit(Action::Dismiss(id)))
    };
    let notification = &entry.notification;
    let icon = match notification.kind {
        NotificationKind::Success => IconData::LUCIDE_CHECK,
        NotificationKind::Information => IconData::LUCIDE_INFO,
        NotificationKind::Warning => IconData::LUCIDE_ALERT_TRIANGLE,
        NotificationKind::Error => IconData::LUCIDE_X,
        NotificationKind::Export => IconData::LUCIDE_DOWNLOAD,
        NotificationKind::Progress => IconData::LUCIDE_REFRESH_CW,
    };
    let actions = if let Some(receipt) = &notification.receipt {
        let path = receipt.path.clone();
        let reveal = {
            let native = cap_native_file_export.clone();
            let service = service.clone();
            let path = path.clone();
            Callback::from(move |_: MouseEvent| {
                let native = native.clone();
                let path = path.clone();
                let service = service.clone();
                spawn_local(async move {
                    if let Err(error) = native.reveal(&path).await {
                        if let Some(service) = service { service.error(error.to_string()); }
                    }
                });
            })
        };
        let copy = {
            let clipboard = cap_navigator.clipboard();
            let path = path.clone();
            let service = service.clone();
            Callback::from(move |_: MouseEvent| {
                let clipboard = clipboard.clone();
                let path = path.clone();
                let service = service.clone();
                spawn_local(async move {
                    let result = copy_hanzi(&clipboard, path.as_str()).await;
                    if let Some(service) = service {
                        match result {
                            Ok(()) => service.success("Path copied"),
                            Err(_) => service.error("Could not copy export path"),
                        }
                    }
                });
            })
        };
        html! {
            <div class="mt-2 flex min-w-0 items-center gap-1">
                <button type="button" onclick={reveal} title={format!("Show {} in folder", path.as_str())} aria-label="Show exported file in folder" class="flex min-w-0 flex-1 items-center gap-1.5 rounded p-1 text-left text-xs text-muted hover:bg-raised hover:text-ink focus-visible:outline-2 focus-visible:outline-accent">
                    <Icon data={IconData::LUCIDE_FOLDER_OPEN} width="15" height="15" class="shrink-0" />
                    <span class="break-all underline">{path.as_str()}</span>
                </button>
                <button type="button" onclick={copy} title="Copy path" aria-label="Copy export path" class="grid size-8 shrink-0 place-items-center rounded hover:bg-raised focus-visible:outline-2 focus-visible:outline-accent"><Icon data={IconData::LUCIDE_COPY} width="15" height="15" /></button>
            </div>
        }
    } else { Html::default() };
    let animation = match phase {
        Phase::Entering => "grid-rows-[0fr] opacity-0 translate-y-2 motion-reduce:translate-y-0",
        Phase::Visible => "grid-rows-[1fr] opacity-100 translate-y-0",
        Phase::Exiting => "grid-rows-[0fr] opacity-0 translate-y-1 motion-reduce:translate-y-0",
    };
    html! {
        <div class={classes!("grid", "shrink-0", "transition-[grid-template-rows,opacity,translate]", "ease-out", "motion-reduce:transition-none", if phase == Phase::Exiting { "duration-[140ms]" } else { "duration-[180ms]" }, animation)}>
            <div class="min-h-0 overflow-hidden">
                <article data-component="app-toast" role={if notification.kind == NotificationKind::Error { "alert" } else { "status" }}
                    class="pointer-events-auto my-1 flex items-start gap-2.5 rounded-xl border border-line bg-surface p-3 text-sm shadow-xl"
                    {onmouseenter} {onmouseleave} {onfocusin} {onfocusout}>
                    <Icon data={icon} width="18" height="18" class={if notification.kind == NotificationKind::Progress { "mt-0.5 shrink-0 text-accent animate-spin motion-reduce:animate-none" } else { "mt-0.5 shrink-0 text-accent" }} />
                    <div class="min-w-0 flex-1">
                        <div class="break-words font-semibold text-ink">{&notification.title}</div>
                        {notification.message.as_ref().map(|message| html! { <p class="mt-1 break-words text-xs text-muted">{message}</p> }).unwrap_or_default()}
                        {actions}
                    </div>
                    <button type="button" title="Dismiss notification" aria-label="Dismiss notification" onclick={dismiss} class="grid size-7 shrink-0 place-items-center rounded text-muted hover:bg-raised focus-visible:outline-2 focus-visible:outline-accent"><Icon data={IconData::LUCIDE_X} width="14" height="14" /></button>
                </article>
            </div>
        </div>
    }
}
