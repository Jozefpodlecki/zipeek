use yew::TargetCast;
use std::mem;
mod geometry;

use geometry::{Rect, insertion};
use web_sys::Element;
use yew::prelude::*;

const DRAG_THRESHOLD: f64 = 6.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortZone {
    Ordered,
    Pool,
}

impl SortZone {
    fn selector(self) -> &'static str {
        match self {
            Self::Ordered => "[data-sort-zone='ordered']",
            Self::Pool => "[data-sort-zone='pool']",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SortDrop {
    pub item: usize,
    pub zone: SortZone,
    pub before: Option<usize>,
}

struct Gesture {
    source: Element,
    zone: SortZone,
    item: usize,
    pointer: i32,
    origin: (f64, f64),
    bounds: Rect,
    label: String,
    dragging: bool,
}

impl Gesture {
    fn exceeded_threshold(&self, x: f64, y: f64) -> bool {
        (x - self.origin.0).hypot(y - self.origin.1) >= DRAG_THRESHOLD
    }

    fn release(&self) {
        if self.source.has_pointer_capture(self.pointer) {
            let _ = self.source.release_pointer_capture(self.pointer);
        }
    }

    fn preview(&self, root: &Element, ordered: &[usize], x: f64, y: f64) -> Visual {
        let origin = bounds(root);
        let left = self.bounds.left + x - self.origin.0;
        let top = self.bounds.top + y - self.origin.1;
        Visual {
            source: (self.zone, self.item),
            label: self.label.clone(),
            ghost: Rect {
                left,
                top,
                right: left + self.bounds.width(),
                bottom: top + self.bounds.height(),
            }
            .relative_to(origin),
            destination: destination(root, self, ordered, x, y),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
struct Destination {
    drop: SortDrop,
    highlight: Rect,
    marker: Option<Rect>,
}

#[derive(Clone, Debug, PartialEq)]
struct Visual {
    source: (SortZone, usize),
    label: String,
    ghost: Rect,
    destination: Option<Destination>,
}

fn bounds(element: &Element) -> Rect {
    let rect = element.get_bounding_client_rect();
    Rect {
        left: rect.left(),
        top: rect.top(),
        right: rect.right(),
        bottom: rect.bottom(),
    }
}

fn destination(
    root: &Element,
    gesture: &Gesture,
    ordered: &[usize],
    x: f64,
    y: f64,
) -> Option<Destination> {
    let origin = bounds(root);
    let zone = root
        .query_selector(SortZone::Ordered.selector())
        .ok()
        .flatten()?;
    let rect = bounds(&zone);
    if rect.contains(x, y) {
        let tiles = ordered
            .iter()
            .filter(|&&id| id != gesture.item)
            .filter_map(|&id| {
                let selector = format!("[data-sort-item='{id}']");
                let tile = zone.query_selector(&selector).ok().flatten()?;
                let anchor = tile
                    .closest("[data-sort-anchor]")
                    .ok()
                    .flatten()
                    .unwrap_or(tile);
                Some((id, bounds(&anchor)))
            })
            .collect::<Vec<_>>();
        let target = insertion(&tiles, x, y);
        return Some(Destination {
            drop: SortDrop {
                item: gesture.item,
                zone: SortZone::Ordered,
                before: target.before,
            },
            highlight: rect.relative_to(origin),
            marker: target.marker.map(|rect| rect.relative_to(origin)),
        });
    }
    if gesture.zone == SortZone::Ordered {
        let zone = root
            .query_selector(SortZone::Pool.selector())
            .ok()
            .flatten()?;
        let rect = bounds(&zone);
        if rect.contains(x, y) {
            return Some(Destination {
                drop: SortDrop {
                    item: gesture.item,
                    zone: SortZone::Pool,
                    before: None,
                },
                highlight: rect.relative_to(origin),
                marker: None,
            });
        }
    }
    None
}

pub struct PointerSort {
    pub root: NodeRef,
    pub down: Callback<PointerEvent>,
    pub motion: Callback<PointerEvent>,
    pub up: Callback<PointerEvent>,
    pub cancel: Callback<PointerEvent>,
    pub keydown: Callback<KeyboardEvent>,
    pub click_allowed: Callback<MouseEvent, bool>,
    pub source: Option<(SortZone, usize)>,
    pub overlay: Html,
}

#[hook]
pub fn use_pointer_sort(
    enabled: bool,
    items: Vec<String>,
    ordered: Vec<usize>,
    on_drop: Callback<SortDrop>,
) -> PointerSort {
    let root = use_node_ref();
    let gesture = use_mut_ref(|| None::<Gesture>);
    let suppress_click = use_mut_ref(|| false);
    let visual = use_state_eq(|| None::<Visual>);
    {
        let gesture = gesture.clone();
        let visual = visual.clone();
        let suppress_click = suppress_click.clone();
        use_effect_with((enabled, items.clone(), ordered.clone()), move |_| {
            if visual.is_some() {
                visual.set(None);
            }
            move || {
                let active = gesture.borrow_mut().take();
                if let Some(active) = active {
                    *suppress_click.borrow_mut() = true;
                    active.release();
                }
            }
        });
    }
    let down = {
        let gesture = gesture.clone();
        let suppress_click = suppress_click.clone();
        let root = root.clone();
        Callback::from(move |event: PointerEvent| {
            if !enabled || event.button() != 0 || !event.is_primary() || gesture.borrow().is_some()
            {
                return;
            }
            *suppress_click.borrow_mut() = false;
            let Some(root) = root.cast::<Element>() else {
                return;
            };
            let Some(source) = event
                .target_dyn_into::<Element>()
                .and_then(|target| target.closest("[data-sort-item]").ok().flatten())
            else {
                return;
            };
            if !root.contains(Some(&source)) || source.has_attribute("disabled") {
                return;
            }
            let Some(item) = source
                .get_attribute("data-sort-item")
                .and_then(|id| id.parse::<usize>().ok())
            else {
                return;
            };
            let Some(label) = items.get(item) else { return };
            let Some(zone) = source.closest("[data-sort-zone]").ok().flatten() else {
                return;
            };
            let zone = match zone.get_attribute("data-sort-zone").as_deref() {
                Some("ordered") => SortZone::Ordered,
                Some("pool") => SortZone::Pool,
                _ => return,
            };
            let pointer = event.pointer_id();
            if source.set_pointer_capture(pointer).is_err() {
                return;
            }
            *gesture.borrow_mut() = Some(Gesture {
                bounds: bounds(&source),
                source,
                item,
                zone,
                pointer,
                origin: (f64::from(event.client_x()), f64::from(event.client_y())),
                label: label.clone(),
                dragging: false,
            });
        })
    };
    let motion = {
        let root = root.clone();
        let gesture = gesture.clone();
        let visual = visual.clone();
        let ordered = ordered.clone();
        Callback::from(move |event: PointerEvent| {
            let mut current = gesture.borrow_mut();
            let Some(active) = current
                .as_mut()
                .filter(|active| active.pointer == event.pointer_id())
            else {
                return;
            };
            let x = f64::from(event.client_x());
            let y = f64::from(event.client_y());
            if !active.dragging && !active.exceeded_threshold(x, y) {
                return;
            }
            let Some(root) = root.cast::<Element>() else {
                return;
            };
            active.dragging = true;
            event.prevent_default();
            visual.set(Some(active.preview(&root, &ordered, x, y)));
        })
    };
    let up = {
        let root = root.clone();
        let gesture = gesture.clone();
        let visual = visual.clone();
        let suppress_click = suppress_click.clone();
        Callback::from(move |event: PointerEvent| {
            let active = {
                let mut current = gesture.borrow_mut();
                if current
                    .as_ref()
                    .is_none_or(|active| active.pointer != event.pointer_id())
                {
                    return;
                }
                current.take()
            };
            let Some(active) = active else { return };
            let x = f64::from(event.client_x());
            let y = f64::from(event.client_y());
            if active.dragging || active.exceeded_threshold(x, y) {
                *suppress_click.borrow_mut() = true;
                event.prevent_default();
                let target = root
                    .cast::<Element>()
                    .and_then(|root| destination(&root, &active, &ordered, x, y));
                active.release();
                visual.set(None);
                if enabled && let Some(target) = target {
                    on_drop.emit(target.drop);
                }
            } else {
                active.release();
            }
        })
    };
    let cancel = {
        let gesture = gesture.clone();
        let visual = visual.clone();
        let suppress_click = suppress_click.clone();
        Callback::from(move |event: PointerEvent| {
            let active = {
                let mut current = gesture.borrow_mut();
                if current
                    .as_ref()
                    .is_none_or(|active| active.pointer != event.pointer_id())
                {
                    return;
                }
                current.take()
            };
            if let Some(active) = active {
                *suppress_click.borrow_mut() = true;
                active.release();
                visual.set(None);
            }
        })
    };
    let keydown = {
        let gesture = gesture.clone();
        let visual = visual.clone();
        let suppress_click = suppress_click.clone();
        Callback::from(move |event: KeyboardEvent| {
            if event.key() != "Escape" {
                return;
            }
            let active = gesture.borrow_mut().take();
            if let Some(active) = active {
                event.prevent_default();
                event.stop_propagation();
                *suppress_click.borrow_mut() = true;
                active.release();
                visual.set(None);
            }
        })
    };
    let click_allowed = Callback::from(move |event: MouseEvent| {
        event.detail() == 0 || !mem::take(&mut *suppress_click.borrow_mut())
    });
    let overlay = visual.as_ref().map(|active| html! {
        <div
            aria-hidden="true"
            class="pointer-events-none absolute inset-0 z-30"
            data-pointer-sort-overlay=""
        >
            if let Some(target) = &active.destination {
                <div
                    class="absolute rounded-xl border border-brand-action bg-accent-soft/20"
                    style={target.highlight.style()}
                    data-pointer-sort-target=""
                />
                if let Some(marker) = target.marker {
                    <div
                        class="absolute rounded-full bg-brand-action"
                        style={marker.style()}
                        data-pointer-sort-insertion=""
                    />
                }
            }
            <div
                class="absolute flex items-center justify-center rounded-lg border border-brand-action bg-raised px-2 text-center font-medium text-ink shadow-lg"
                style={active.ghost.style()}
                data-pointer-sort-ghost=""
            >
                {&active.label}
            </div>
        </div>
    }).unwrap_or_default();
    PointerSort {
        root,
        down,
        motion,
        up,
        cancel,
        keydown,
        click_allowed,
        source: visual.as_ref().map(|active| active.source),
        overlay,
    }
}
