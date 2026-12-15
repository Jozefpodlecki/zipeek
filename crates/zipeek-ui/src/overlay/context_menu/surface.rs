use super::touch::TouchGesture;
use crate::listener::ScopedListener;
use std::{cell::RefCell, rc::Rc};
use web_sys::wasm_bindgen::JsCast;
use web_sys::{
    EventTarget, HtmlElement, KeyboardEvent, MouseEvent, Node, PointerEvent, ShowPopoverOptions,
};
use yew::NodeRef;

const VIEWPORT_MARGIN: f64 = 8.0;

#[derive(Clone)]
pub struct MenuSurface {
    anchor: HtmlElement,
    popup: HtmlElement,
}

impl MenuSurface {
    pub fn from_refs(anchor: &NodeRef, popup: &NodeRef) -> Option<Self> {
        Some(Self {
            anchor: anchor.cast()?,
            popup: popup.cast()?,
        })
    }

    fn is_open(&self) -> bool {
        self.popup.matches(":popover-open").unwrap_or(false)
    }

    fn open_at_anchor(&self) -> bool {
        let rect = self.anchor.get_bounding_client_rect();
        self.open(rect.left(), rect.bottom())
    }

    fn open(&self, x: f64, y: f64) -> bool {
        if self.anchor.has_attribute("disabled") {
            return false;
        }
        if !self.is_open() {
            let options = ShowPopoverOptions::new();
            options.set_source(&self.anchor);
            if let Err(error) = self.popup.show_popover_with_options(&options) {
                web_sys::console::error_1(&error);
                return false;
            }
        }
        self.place(x, y);
        self.sync_expanded();
        if let Some(first) = self.enabled_items().first() {
            let _ = first.focus();
        } else {
            let _ = self.popup.focus();
        }
        true
    }

    pub fn close(&self, restore_focus: bool) {
        if self.is_open()
            && let Err(error) = self.popup.hide_popover()
        {
            web_sys::console::error_1(&error);
        }
        self.sync_expanded();
        if restore_focus {
            let _ = self.anchor.focus();
        }
    }

    fn sync_expanded(&self) {
        let _ = self.anchor.set_attribute(
            "aria-expanded",
            if self.is_open() { "true" } else { "false" },
        );
    }

    fn place(&self, x: f64, y: f64) {
        let Some(window) = web_sys::window() else {
            return;
        };
        let Some(width) = window.inner_width().ok().and_then(|value| value.as_f64()) else {
            return;
        };
        let Some(height) = window.inner_height().ok().and_then(|value| value.as_f64()) else {
            return;
        };
        let (left, top, width, height) = window.visual_viewport().map_or(
            (0.0, 0.0, width, height),
            |viewport| {
                (
                    viewport.offset_left(),
                    viewport.offset_top(),
                    viewport.width(),
                    viewport.height(),
                )
            },
        );
        let style = self.popup.style();
        let _ = style.set_property(
            "max-width",
            &format!("{}px", (width - 2.0 * VIEWPORT_MARGIN).max(1.0)),
        );
        let _ = style.set_property(
            "max-height",
            &format!("{}px", (height - 2.0 * VIEWPORT_MARGIN).max(1.0)),
        );
        let rect = self.popup.get_bounding_client_rect();
        let min_x = left + VIEWPORT_MARGIN;
        let min_y = top + VIEWPORT_MARGIN;
        let max_x = (left + width - VIEWPORT_MARGIN - rect.width()).max(min_x);
        let max_y = (top + height - VIEWPORT_MARGIN - rect.height()).max(min_y);
        let _ = style.set_property("left", &format!("{}px", x.clamp(min_x, max_x)));
        let _ = style.set_property("top", &format!("{}px", y.clamp(min_y, max_y)));
    }

    fn enabled_items(&self) -> Vec<HtmlElement> {
        let Ok(items) = self.popup.query_selector_all("[role='menuitem']:not(:disabled)") else {
            return Vec::new();
        };
        (0..items.length())
            .filter_map(|index| items.item(index)?.dyn_into().ok())
            .collect()
    }

    fn navigate(&self, key: &str) {
        let items = self.enabled_items();
        if items.is_empty() {
            return;
        }
        let current = items
            .iter()
            .position(|item| item.matches(":focus").unwrap_or(false));
        let next = match key {
            "Home" => 0,
            "End" => items.len() - 1,
            "ArrowDown" => current.map_or(0, |index| (index + 1) % items.len()),
            "ArrowUp" => current.map_or(items.len() - 1, |index| {
                (index + items.len() - 1) % items.len()
            }),
            _ => return,
        };
        let _ = items[next].focus();
    }

    pub fn bind(&self, id: &str) -> Vec<ScopedListener> {
        let _ = self.anchor.set_attribute("aria-haspopup", "menu");
        let _ = self.anchor.set_attribute("aria-controls", id);
        self.sync_expanded();
        let anchor: EventTarget = self.anchor.clone().into();
        let popup: EventTarget = self.popup.clone().into();
        let touch = Rc::new(RefCell::new(TouchGesture::default()));
        let mut listeners = Vec::new();
        {
            let surface = self.clone();
            let touch = touch.clone();
            listeners.extend(ScopedListener::new(anchor.clone(), "contextmenu", false, move |event| {
                let Ok(event) = event.dyn_into::<MouseEvent>() else { return };
                let opened = if event.client_x() == 0 && event.client_y() == 0 {
                    surface.open_at_anchor()
                } else {
                    surface.open(f64::from(event.client_x()), f64::from(event.client_y()))
                };
                if opened {
                    touch.borrow_mut().native_context_menu();
                    event.prevent_default();
                    event.stop_propagation();
                }
            }));
        }
        {
            let surface = self.clone();
            listeners.extend(ScopedListener::new(anchor.clone(), "keydown", false, move |event| {
                let Ok(event) = event.dyn_into::<KeyboardEvent>() else { return };
                if (event.key() == "ContextMenu" || (event.shift_key() && event.key() == "F10"))
                    && surface.open_at_anchor()
                {
                    event.prevent_default();
                    event.stop_propagation();
                }
            }));
        }
        {
            let touch = touch.clone();
            listeners.extend(ScopedListener::new(anchor.clone(), "pointerdown", false, move |event| {
                if let Ok(event) = event.dyn_into::<PointerEvent>() {
                    touch.borrow_mut().begin(&event);
                }
            }));
        }
        {
            let touch = touch.clone();
            listeners.extend(ScopedListener::new(anchor.clone(), "pointermove", false, move |event| {
                if let Ok(event) = event.dyn_into::<PointerEvent>() {
                    touch.borrow_mut().moved(&event);
                }
            }));
        }
        {
            let surface = self.clone();
            let touch = touch.clone();
            listeners.extend(ScopedListener::new(anchor.clone(), "pointerup", false, move |event| {
                let Ok(event) = event.dyn_into::<PointerEvent>() else { return };
                if touch.borrow_mut().finish(&event)
                    && surface.open(f64::from(event.client_x()), f64::from(event.client_y()))
                {
                    event.prevent_default();
                    event.stop_propagation();
                }
            }));
        }
        for name in ["pointercancel", "pointerleave"] {
            let touch = touch.clone();
            listeners.extend(ScopedListener::new(anchor.clone(), name, false, move |_| {
                touch.borrow_mut().cancel();
            }));
        }
        listeners.extend(ScopedListener::new(anchor, "click", true, move |event| {
            if touch.borrow_mut().take_suppressed_click()
                && (event.dyn_ref::<MouseEvent>().is_some_and(|event| event.detail() > 0)
                    || event.dyn_ref::<PointerEvent>().is_some_and(|event| event.pointer_type() == "touch"))
            {
                event.prevent_default();
                event.stop_immediate_propagation();
            }
        }));
        {
            let surface = self.clone();
            listeners.extend(ScopedListener::new(popup.clone(), "keydown", false, move |event| {
                let Ok(event) = event.dyn_into::<KeyboardEvent>() else { return };
                match event.key().as_str() {
                    "Escape" => surface.close(true),
                    "Tab" => {
                        surface.close(true);
                        return;
                    }
                    key @ ("ArrowDown" | "ArrowUp" | "Home" | "End") => surface.navigate(key),
                    _ => return,
                }
                event.prevent_default();
                event.stop_propagation();
            }));
        }
        {
            let surface = self.clone();
            let active_listeners = RefCell::new(Vec::new());
            listeners.extend(ScopedListener::new(popup.clone(), "toggle", false, move |_| {
                surface.sync_expanded();
                let mut active = active_listeners.borrow_mut();
                if surface.is_open() {
                    if active.is_empty() {
                        *active = surface.open_listeners();
                    }
                } else {
                    active.clear();
                }
            }));
        }
        listeners.extend(ScopedListener::new(popup, "contextmenu", false, move |event| {
            event.prevent_default();
            event.stop_propagation();
        }));
        listeners
    }

    fn open_listeners(&self) -> Vec<ScopedListener> {
        let Some(window) = web_sys::window() else {
            return Vec::new();
        };
        let mut targets = vec![
            (window.clone().unchecked_into::<EventTarget>(), "resize", false),
            (window.clone().unchecked_into::<EventTarget>(), "scroll", true),
            (window.clone().unchecked_into::<EventTarget>(), "focusin", true),
            (window.clone().unchecked_into::<EventTarget>(), "blur", false),
        ];
        if let Some(viewport) = window.visual_viewport() {
            targets.push((viewport.clone().unchecked_into::<EventTarget>(), "resize", false));
            targets.push((viewport.unchecked_into::<EventTarget>(), "scroll", false));
        }
        targets
            .into_iter()
            .filter_map(|(target, name, capture)| {
                let surface = self.clone();
                ScopedListener::new(target, name, capture, move |event| {
                    let node = event.target().and_then(|target| target.dyn_into::<Node>().ok());
                    let inside_popup = node.as_ref().is_some_and(|node| surface.popup.contains(Some(node)));
                    let inside_anchor = node.as_ref().is_some_and(|node| surface.anchor.contains(Some(node)));
                    match event.type_().as_str() {
                        "scroll" if inside_popup => (),
                        "focusin" if inside_popup || inside_anchor => (),
                        _ => surface.close(false),
                    }
                })
            })
            .collect()
    }

    pub fn detach(&self) {
        self.close(false);
        for attribute in ["aria-haspopup", "aria-controls", "aria-expanded"] {
            let _ = self.anchor.remove_attribute(attribute);
        }
    }
}
