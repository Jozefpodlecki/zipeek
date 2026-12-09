use super::map::WorldMapProps;
use js_sys::Array;
use std::{cell::RefCell, collections::BTreeMap, rc::Rc};
use web_sys::FocusOptions;
use zipeek_browser::world_artwork::{ArtworkError, WorldArtwork};

use gloo::events::{EventListener, EventListenerOptions};
use gloo::render::{AnimationFrame, request_animation_frame};
use wasm_bindgen::{JsCast, closure::Closure};
use web_sys::{Element, HtmlElement, ResizeObserver, WheelEvent};
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_core::material::{WorldFeature, WorldFeatureId};

use super::camera::{Camera, Viewport};
use super::illumination::{paint_progress, prepare_mask};

const MAP_CLASSES: &str = "absolute inset-0 touch-none select-none overflow-hidden text-accent cursor-theme-grab
    data-[panning=true]:cursor-theme-grabbing [&[data-panning=true]_.world-feature]:cursor-theme-grabbing
    [&_.world-atlas]:absolute [&_.world-atlas]:inset-0 [&_.world-atlas]:block [&_.world-atlas]:size-full [&_.world-atlas]:overflow-hidden
    [&_.world-art]:pointer-events-none
    [&_:where(.world-feature)]:fill-transparent [&_:where(.world-feature)]:stroke-transparent
    [&_:where(.world-feature)]:pointer-events-none [&_.world-feature]:[vector-effect:non-scaling-stroke]
    [&_.world-feature[data-enabled=true]]:[pointer-events:all] [&_.world-feature[data-enabled=true]]:cursor-theme-pointer
    [&_.world-feature[data-enabled=true]:where([data-complete=true])]:stroke-current
    [&_.world-feature[data-enabled=true]:where([data-complete=true])]:[stroke-width:1]
    [&_.world-feature[data-enabled=true]:where([data-complete=true])]:[stroke-opacity:.5]
    [&_.world-feature[data-complete=true]]:drop-shadow-[0_0_3px_currentColor]
    [&_.world-feature[data-enabled=true]:not([aria-selected=true]):hover]:fill-current
    [&_.world-feature[data-enabled=true]:not([aria-selected=true]):hover]:[fill-opacity:.12]
    [&_.world-feature[data-enabled=true]:not([aria-selected=true]):hover]:stroke-current
    [&_.world-feature[data-enabled=true]:not([aria-selected=true]):hover]:[stroke-width:1.5]
    [&:focus-visible_.world-feature[data-keyboard-active=true]:not([aria-selected=true])]:fill-current
    [&:focus-visible_.world-feature[data-keyboard-active=true]:not([aria-selected=true])]:[fill-opacity:.12]
    [&:focus-visible_.world-feature[data-keyboard-active=true]:not([aria-selected=true])]:stroke-current
    [&:focus-visible_.world-feature[data-keyboard-active=true]:not([aria-selected=true])]:[stroke-width:1.5]
    [&_.world-feature[data-enabled=true][aria-selected=true]]:fill-current
    [&_.world-feature[data-enabled=true][aria-selected=true]]:[fill-opacity:.22]
    [&_.world-feature[data-enabled=true][aria-selected=true]]:stroke-current
    [&_.world-feature[data-enabled=true][aria-selected=true]]:[stroke-width:2]";
const CONTROL_CLASSES: &str = "grid size-9 place-items-center rounded-md text-ink cursor-theme-pointer hover:bg-raised focus-visible:outline-2 focus-visible:outline-accent";

fn schedule_paint(
    camera: &Rc<RefCell<Camera>>,
    host: &NodeRef,
    pending: &Rc<RefCell<Option<AnimationFrame>>>,
) {
    if pending.borrow().is_some() {
        return;
    }
    let camera = camera.clone();
    let host = host.clone();
    let slot = Rc::downgrade(pending);
    let frame = request_animation_frame(move |_| {
        if let Some(slot) = slot.upgrade() {
            drop(slot.borrow_mut().take());
            camera.borrow_mut().paint(&host);
        }
    });
    *pending.borrow_mut() = Some(frame);
}

fn hit(event: &PointerEvent) -> Option<WorldFeatureId> {
    let element = event.target()?.dyn_into::<Element>().ok()?;
    element
        .closest("[data-world-feature][data-enabled='true']")
        .ok()??
        .get_attribute("data-world-feature")?
        .parse()
        .ok()
}

fn set_panning(host: &NodeRef, panning: bool) {
    if let Some(element) = host.cast::<Element>() {
        if let Err(error) =
            element.set_attribute("data-panning", if panning { "true" } else { "false" })
        {
            log::warn!("Could not update map pointer state: {error:?}");
        }
    }
}

#[derive(Default)]
struct Gesture {
    pointers: BTreeMap<i32, (f64, f64)>,
    pressed: Option<WorldFeatureId>,
    moved: bool,
    travel: f64,
}

impl Gesture {
    fn begin(&mut self, event: &PointerEvent) {
        if self.pointers.is_empty() {
            self.pressed = hit(event);
            self.moved = false;
            self.travel = 0.0;
        } else {
            self.moved = true;
        }
        self.pointers.insert(
            event.pointer_id(),
            (f64::from(event.client_x()), f64::from(event.client_y())),
        );
    }

    fn motion(&mut self, event: &PointerEvent, viewport: Viewport, camera: &mut Camera) -> bool {
        let id = event.pointer_id();
        let Some(old) = self.pointers.get(&id).copied() else {
            return false;
        };
        let new = (f64::from(event.client_x()), f64::from(event.client_y()));
        let dx = new.0 - old.0;
        let dy = new.1 - old.1;
        self.travel += dx.hypot(dy);
        self.moved |= self.travel > 4.0;
        if let Some(other) = self
            .pointers
            .iter()
            .find(|(key, _)| **key != id)
            .map(|(_, point)| *point)
        {
            let before = (old.0 - other.0).hypot(old.1 - other.1);
            let after = (new.0 - other.0).hypot(new.1 - other.1);
            self.moved = true;
            camera.pan(viewport, dx / 2.0, dy / 2.0);
            if before > 1.0 && after > 1.0 {
                let anchor = viewport.anchor((new.0 + other.0) / 2.0, (new.1 + other.1) / 2.0);
                camera.zoom(viewport, after / before, anchor);
            }
        } else if self.moved {
            camera.pan(viewport, dx, dy);
        }
        self.pointers.insert(id, new);
        self.moved
    }

    fn finish(&mut self, id: i32) -> Option<Option<WorldFeatureId>> {
        self.pointers.remove(&id)?;
        if self.pointers.is_empty() {
            let target = self.pressed.take();
            if !self.moved {
                return Some(target);
            }
        }
        None
    }

    fn cancel(&mut self, id: i32) {
        if self.pointers.remove(&id).is_some() {
            self.pressed = None;
            self.moved = true;
        }
    }
}

fn feature_center(host: &Element, feature: &WorldFeature) -> Option<(f64, f64)> {
    let element = host.query_selector(&format!("#{}", feature.id)).ok()??;
    let bounds = element.get_bounding_client_rect();
    Some((
        bounds.left() + bounds.width() / 2.0,
        bounds.top() + bounds.height() / 2.0,
    ))
}

fn directional_neighbor(
    host: &NodeRef,
    features: &[WorldFeature],
    current: usize,
    direction: (f64, f64),
) -> Option<usize> {
    let host = host.cast::<Element>()?;
    let origin = feature_center(&host, features.get(current)?)?;
    features
        .iter()
        .enumerate()
        .filter_map(|(index, feature)| {
            if index == current {
                return None;
            }
            let center = feature_center(&host, feature)?;
            let dx = center.0 - origin.0;
            let dy = center.1 - origin.1;
            let forward = dx * direction.0 + dy * direction.1;
            if forward <= 0.0 {
                return None;
            }
            let sideways = (dx * direction.1 - dy * direction.0).abs();
            Some((index, forward + sideways * 2.0))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(index, _)| index)
}

fn reveal_keyboard_feature(
    host: &NodeRef,
    camera: &Rc<RefCell<Camera>>,
    pending: &Rc<RefCell<Option<AnimationFrame>>>,
    feature: &WorldFeature,
) {
    let Some(viewport) = Viewport::read(host) else {
        return;
    };
    let Some(element) = host.cast::<Element>() else {
        return;
    };
    let Some(center) = feature_center(&element, feature) else {
        return;
    };
    let anchor = (center.0 - viewport.left, center.1 - viewport.top);
    let target = (
        anchor.0.clamp(viewport.width * 0.1, viewport.width * 0.9),
        anchor.1.clamp(viewport.height * 0.1, viewport.height * 0.9),
    );
    if target != anchor {
        camera
            .borrow_mut()
            .pan(viewport, target.0 - anchor.0, target.1 - anchor.1);
        schedule_paint(camera, host, pending);
    }
}

#[derive(Properties, PartialEq)]
pub struct WorldMapCanvasProps {
    pub map: WorldMapProps,
    pub artwork: WorldArtwork,
    pub on_failure: Callback<ArtworkError>,
}

#[function_component(WorldMapCanvas)]
pub fn world_map_canvas(properties: &WorldMapCanvasProps) -> Html {
    let props = &properties.map;
    let host = use_node_ref();
    let camera = use_mut_ref(Camera::default);
    let pending = use_mut_ref(|| None::<AnimationFrame>);
    let gesture = use_mut_ref(Gesture::default);
    let active = use_state_eq(|| 0_usize);
    let enabled = props
        .features
        .iter()
        .filter(|feature| feature.set_count > 0)
        .cloned()
        .collect::<Vec<_>>();
    {
        let host = host.clone();
        let camera = camera.clone();
        let pending = pending.clone();
        let artwork = properties.artwork.clone();
        let on_failure = properties.on_failure.clone();
        use_effect_with(artwork, move |artwork| {
            let element = host.cast::<Element>();
            let attachment = match &element {
                Some(element) => match artwork.attach(element) {
                    Ok(attachment) => Some(attachment),
                    Err(error) => {
                        on_failure.emit(error);
                        None
                    }
                },
                None => {
                    on_failure.emit(ArtworkError::Structure("Missing world artwork host"));
                    None
                }
            };
            if attachment.is_some() {
                camera.borrow_mut().paint(&host);
            }
            let resize_host = host.clone();
            let resize_camera = camera.clone();
            let resize_pending = pending.clone();
            let callback = Closure::wrap(Box::new(move |_: Array, _: ResizeObserver| {
                schedule_paint(&resize_camera, &resize_host, &resize_pending);
            }) as Box<dyn FnMut(Array, ResizeObserver)>);
            let observer = match ResizeObserver::new(callback.as_ref().unchecked_ref()) {
                Ok(observer) => Some(observer),
                Err(error) => {
                    log::warn!("Could not observe map viewport: {error:?}");
                    None
                }
            };
            if let (Some(observer), Some(element)) = (&observer, &element) {
                observer.observe(element);
            }
            schedule_paint(&camera, &host, &pending);
            move || {
                if let Some(observer) = observer {
                    observer.disconnect();
                }
                drop(callback);
                drop(pending.borrow_mut().take());
                drop(attachment);
            }
        });
    }
    {
        let host = host.clone();
        use_effect_with(props.features.clone(), move |features| {
            if let Some(element) = host.cast::<Element>() {
                if let Err(error) = prepare_mask(&element, features) {
                    log::error!("Preparing world illumination failed: {error:?}");
                }
            }
            || ()
        });
    }
    {
        let host = host.clone();
        use_effect_with(
            (props.features.clone(), props.selected.clone(), *active),
            move |(features, selected, index)| {
                if let Some(element) = host.cast::<Element>() {
                    let mut i = 0;
                    for feature in features.iter() {
                        let enabled = feature.set_count > 0;
                        if let Ok(Some(path)) = element.query_selector(&format!("#{}", feature.id))
                        {
                            let _ = path.set_attribute(
                                "data-enabled",
                                if enabled { "true" } else { "false" },
                            );
                            let _ = path.set_attribute(
                                "role",
                                if enabled { "option" } else { "presentation" },
                            );
                            let _ = path.set_attribute(
                                "aria-selected",
                                if selected.as_ref() == Some(&feature.id) {
                                    "true"
                                } else {
                                    "false"
                                },
                            );
                            let _ = path.set_attribute(
                                "data-keyboard-active",
                                if enabled && i == *index {
                                    "true"
                                } else {
                                    "false"
                                },
                            );
                        }
                        if enabled {
                            i += 1;
                        }
                    }
                }
                || ()
            },
        );
    }
    {
        let host = host.clone();
        use_effect_with(
            (props.features.clone(), props.progress.clone()),
            move |(features, progress)| {
                if let Some(element) = host.cast::<Element>() {
                    if let Err(error) = paint_progress(&element, features, progress) {
                        log::error!("Painting world illumination failed: {error:?}");
                    }
                }
                || ()
            },
        );
    }
    {
        let host = host.clone();
        let camera = camera.clone();
        let pending = pending.clone();
        use_effect_with((), move |_| {
            let listener = host.cast::<Element>().map(|element| {
                EventListener::new_with_options(
                    &element,
                    "wheel",
                    EventListenerOptions::enable_prevent_default(),
                    move |event| {
                        let Some(event) = event.dyn_ref::<WheelEvent>() else {
                            return;
                        };
                        let Some(viewport) = Viewport::read(&host) else {
                            return;
                        };
                        event.prevent_default();
                        let unit = match event.delta_mode() {
                            1 => 16.0,
                            2 => viewport.height,
                            _ => 1.0,
                        };
                        let delta = (event.delta_y() * unit).clamp(-1000.0, 1000.0);
                        let anchor = viewport
                            .anchor(f64::from(event.client_x()), f64::from(event.client_y()));
                        camera
                            .borrow_mut()
                            .zoom(viewport, (-delta * 0.0015).exp(), anchor);
                        schedule_paint(&camera, &host, &pending);
                    },
                )
            });
            move || drop(listener)
        });
    }
    let down = {
        let gesture = gesture.clone();
        let host = host.clone();
        Callback::from(move |event: PointerEvent| {
            if event.button() != 0 {
                return;
            }
            gesture.borrow_mut().begin(&event);
            if let Some(element) = host.cast::<HtmlElement>() {
                let options = FocusOptions::new();
                options.set_prevent_scroll(true);
                let _ = element.focus_with_options(&options);
                if let Err(error) = element.set_pointer_capture(event.pointer_id()) {
                    log::warn!("Could not capture map pointer: {error:?}");
                }
            }
        })
    };
    let motion = {
        let gesture = gesture.clone();
        let host = host.clone();
        let camera = camera.clone();
        let pending = pending.clone();
        Callback::from(move |event: PointerEvent| {
            let Some(viewport) = Viewport::read(&host) else {
                return;
            };
            if gesture
                .borrow_mut()
                .motion(&event, viewport, &mut camera.borrow_mut())
            {
                set_panning(&host, true);
                schedule_paint(&camera, &host, &pending);
            }
        })
    };
    let up = {
        let gesture = gesture.clone();
        let host = host.clone();
        let select = props.on_select.clone();
        Callback::from(move |event: PointerEvent| {
            let result = gesture.borrow_mut().finish(event.pointer_id());
            if gesture.borrow().pointers.is_empty() {
                set_panning(&host, false);
            }
            if let Some(element) = host.cast::<Element>() {
                if element.has_pointer_capture(event.pointer_id()) {
                    let _ = element.release_pointer_capture(event.pointer_id());
                }
            }
            if let Some(target) = result {
                select.emit(target);
            }
        })
    };
    let cancel = {
        let gesture = gesture.clone();
        let host = host.clone();
        Callback::from(move |event: PointerEvent| {
            gesture.borrow_mut().cancel(event.pointer_id());
            if gesture.borrow().pointers.is_empty() {
                set_panning(&host, false);
            }
        })
    };
    let double_click = {
        let host = host.clone();
        let camera = camera.clone();
        let pending = pending.clone();
        Callback::from(move |event: MouseEvent| {
            if let Some(viewport) = Viewport::read(&host) {
                let anchor =
                    viewport.anchor(f64::from(event.client_x()), f64::from(event.client_y()));
                camera.borrow_mut().zoom(viewport, 1.5, anchor);
                schedule_paint(&camera, &host, &pending);
            }
        })
    };
    let keyboard = {
        let active = active.clone();
        let select = props.on_select.clone();
        let enabled = enabled.clone();
        let host = host.clone();
        let camera = camera.clone();
        let pending = pending.clone();
        Callback::from(move |event: KeyboardEvent| {
            if enabled.is_empty() {
                return;
            }
            let index = (*active).min(enabled.len() - 1);
            let next = match event.key().as_str() {
                "ArrowRight" => directional_neighbor(&host, &enabled, index, (1.0, 0.0)),
                "ArrowLeft" => directional_neighbor(&host, &enabled, index, (-1.0, 0.0)),
                "ArrowDown" => directional_neighbor(&host, &enabled, index, (0.0, 1.0)),
                "ArrowUp" => directional_neighbor(&host, &enabled, index, (0.0, -1.0)),
                "Home" => Some(0),
                "End" => Some(enabled.len() - 1),
                "Enter" | " " => {
                    select.emit(Some(enabled[index].id.clone()));
                    None
                }
                "Escape" => {
                    select.emit(None);
                    None
                }
                _ => return,
            };
            if let Some(next) = next {
                active.set(next);
                reveal_keyboard_feature(&host, &camera, &pending, &enabled[next]);
            }
            event.prevent_default();
        })
    };
    let zoom_button = |factor: f64| {
        let camera = camera.clone();
        let host = host.clone();
        let pending = pending.clone();
        Callback::from(move |_: MouseEvent| {
            if let Some(viewport) = Viewport::read(&host) {
                if factor == 0.0 {
                    camera.borrow_mut().fit();
                } else {
                    camera
                        .borrow_mut()
                        .zoom(viewport, factor, viewport.center());
                }
                schedule_paint(&camera, &host, &pending);
            }
        })
    };
    let active_id = enabled.get(*active).map(|feature| feature.id.to_string());
    html! {
        <>
            <div ref={host.clone()} class={MAP_CLASSES} data-component="courses-map" role="listbox" tabindex="0"
                aria-label="World locations" aria-activedescendant={active_id} onkeydown={keyboard}
                onpointerdown={down} onpointermove={motion} onpointerup={up} onpointercancel={cancel.clone()}
                onlostpointercapture={cancel} ondblclick={double_click} />
            <div class="absolute bottom-3 left-3 flex gap-1 rounded-lg border border-line bg-surface p-1">
                {for [(IconData::LUCIDE_PLUS, "Zoom in", 1.25), (IconData::LUCIDE_MINUS, "Zoom out", 0.8), (IconData::LUCIDE_MAXIMIZE, "Fit map", 0.0)].into_iter().map(|(icon, label, factor)| html! {
                    <button type="button" aria-label={label} title={label} class={CONTROL_CLASSES} onclick={zoom_button(factor)}>
                        <Icon data={icon} width="18px" height="18px" />
                    </button>
                })}
            </div>
        </>
    }
}
