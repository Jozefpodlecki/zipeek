mod surface;
mod touch;

use self::surface::MenuSurface;
use std::sync::atomic::{AtomicUsize, Ordering};
use yew::prelude::*;
use yew_icons::{Icon, IconData};

static NEXT_MENU_ID: AtomicUsize = AtomicUsize::new(1);

/// One command, not a persistent selection. The feature owns the action.
#[derive(Clone, PartialEq)]
pub struct ContextMenuItem {
    label: AttrValue,
    icon: IconData,
    unavailable: Option<AttrValue>,
    action: Callback<()>,
}

impl ContextMenuItem {
    pub fn new(label: impl Into<AttrValue>, icon: IconData, action: Callback<()>) -> Self {
        Self {
            label: label.into(),
            icon,
            unavailable: None,
            action,
        }
    }

    pub fn unavailable(mut self, reason: impl Into<AttrValue>) -> Self {
        self.unavailable = Some(reason.into());
        self
    }
}

#[derive(Properties, PartialEq)]
pub struct ContextMenuProps {
    /// Ref of the existing semantic button. The menu does not wrap or replace it.
    pub anchor: NodeRef,
    pub label: AttrValue,
    pub items: Vec<ContextMenuItem>,
}

#[function_component(ContextMenu)]
pub fn context_menu(props: &ContextMenuProps) -> Html {
    let popup = use_node_ref();
    let id = use_state(|| {
        format!("zipeek-context-menu-{}", NEXT_MENU_ID.fetch_add(1, Ordering::Relaxed))
    });
    use_effect_with(
        (props.anchor.clone(), popup.clone(), (*id).clone()),
        |(anchor, popup, id)| {
            let surface = MenuSurface::from_refs(anchor, popup);
            let listeners = surface
                .as_ref()
                .map(|surface| surface.bind(id))
                .unwrap_or_default();
            move || {
                drop(listeners);
                if let Some(surface) = surface {
                    surface.detach();
                }
            }
        },
    );

    html! {
        <div
            ref={popup.clone()}
            id={(*id).clone()}
            popover="auto"
            role="menu"
            tabindex="-1"
            aria-label={props.label.clone()}
            data-ui="context-menu"
            class="fixed inset-auto m-0 min-w-0 w-max overflow-y-auto overscroll-contain rounded-lg border border-line bg-surface p-1 text-ink shadow-xl"
        >
            {for props.items.iter().map(|item| {
                let action = item.action.clone();
                let anchor = props.anchor.clone();
                let popup = popup.clone();
                let on_click = Callback::from(move |event: MouseEvent| {
                    event.stop_propagation();
                    if let Some(surface) = MenuSurface::from_refs(&anchor, &popup) {
                        surface.close(true);
                    }
                    action.emit(());
                });
                html! {
                    <button
                        type="button"
                        role="menuitem"
                        tabindex="-1"
                        data-part="item"
                        disabled={item.unavailable.is_some()}
                        aria-disabled={item.unavailable.is_some().to_string()}
                        title={item.unavailable.clone()}
                        class="flex min-h-9 w-full items-center gap-2 rounded-md px-3 py-1.5 text-start text-sm hover:bg-raised focus-visible:bg-raised focus-visible:outline-2 focus-visible:outline-accent disabled:opacity-40 disabled:hover:bg-transparent max-lg:min-h-12"
                        onclick={on_click}
                    >
                        <Icon
                            data={item.icon}
                            width="16px"
                            height="16px"
                            class="shrink-0"
                        />
                        <span class="min-w-0 break-words">{item.label.clone()}</span>
                    </button>
                }
            })}
        </div>
    }
}
