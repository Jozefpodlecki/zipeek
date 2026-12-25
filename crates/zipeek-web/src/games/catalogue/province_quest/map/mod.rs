use std::{cell::RefCell, collections::HashMap, mem::take, rc::Rc};
use zipeek_ui::button::IconButton;

use gloo::events::{EventListener, EventListenerOptions};
use zipeek_browser::animation::FrameQueue;

use wasm_bindgen::JsCast;
use web_sys::{Element, WheelEvent};
use yew::prelude::*;
use yew_icons::IconData;
use zipeek_exercises::province_quest::*;

use super::viewport::*;

mod region;

use region::{MapRegion as MapRegionPath, RegionVisualState};

struct CapturedDrag {
    gesture: DragGesture,
    target: Element,
}

impl Drop for CapturedDrag {
    fn drop(&mut self) {
        if self.target.has_pointer_capture(self.gesture.pointer_id)
            && let Err(error) = self.target.release_pointer_capture(self.gesture.pointer_id)
        {
            log::warn!("Could not release map pointer: {error:?}");
        }
    }
}

struct Camera {
    viewport: MapViewport,
    drag: Option<CapturedDrag>,
    suppress_click: bool,
    frame: FrameQueue,
}

impl Camera {
    fn new(base: ViewBox) -> Self {
        Self {
            viewport: MapViewport::new(base),
            drag: None,
            suppress_click: false,
            frame: FrameQueue::default(),
        }
    }

    fn paint(camera: &Rc<RefCell<Self>>, svg: &NodeRef, limits: &UseStateHandle<(bool, bool)>) {
        let queue = camera.borrow().frame.clone();
        let weak = Rc::downgrade(camera);
        let svg = svg.clone();
        let limits = limits.clone();
        queue.schedule(move |_, _| {
            let Some(camera) = weak.upgrade() else {
                return;
            };
            let viewport = camera.borrow().viewport;
            if let Some(element) = svg.cast::<Element>()
                && let Err(error) = element.set_attribute("viewBox", &viewport.view_box())
            {
                log::warn!("Could not paint map camera: {error:?}");
            }
            limits.set((viewport.zoom >= 5.0, viewport.zoom <= 1.0));
        });
    }
}

#[derive(Properties)]
pub struct RegionMapProps {
    pub map: Rc<GeoDataset>,
    pub parent_id: Option<String>,
    pub parent_picker: bool,
    pub selected_id: Option<String>,
    pub correct_id: Option<String>,
    pub on_select: Callback<String>,
    pub disabled: bool,
    pub highlighted: bool,
    pub reveal_names: bool,
}

impl PartialEq for RegionMapProps {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.map, &other.map)
            && self.parent_id == other.parent_id
            && self.parent_picker == other.parent_picker
            && self.selected_id == other.selected_id
            && self.correct_id == other.correct_id
            && self.disabled == other.disabled
            && self.highlighted == other.highlighted
            && self.reveal_names == other.reveal_names
            && self.on_select == other.on_select
    }
}

pub fn eligible_parent_regions(map: &GeoDataset) -> Vec<&MapRegion> {
    map.provinces()
        .into_iter()
        .filter(|province| !map.children_of(&province.id).is_empty())
        .collect()
}

fn selectable_regions<'a>(
    map: &'a GeoDataset,
    parent: Option<&str>,
    parent_picker: bool,
) -> Vec<&'a MapRegion> {
    match parent {
        Some(parent) => map.children_of(parent),
        None if parent_picker => eligible_parent_regions(map),
        None => map.provinces(),
    }
}

#[function_component(RegionMap)]
pub fn region_map(props: &RegionMapProps) -> Html {
    let regions = selectable_regions(&props.map, props.parent_id.as_deref(), props.parent_picker);
    let base_view_box = props
        .parent_id
        .as_deref()
        .and_then(|id| props.map.regions.iter().find(|region| region.id == id))
        .and_then(zoom_view_box)
        .unwrap_or_else(|| props.map.view_box.clone());
    let base = ViewBox::parse(&base_view_box).unwrap_or(ViewBox {
        x: 0.0,
        y: 0.0,
        width: 1000.0,
        height: 600.0,
    });
    let svg = use_node_ref();
    let camera = use_mut_ref(move || Camera::new(base));
    let limits = use_state_eq(|| (false, true));
    {
        let camera = camera.clone();
        let svg = svg.clone();
        let limits = limits.clone();
        let identity = (
            Rc::as_ptr(&props.map) as usize,
            props.parent_id.clone(),
            base_view_box.clone(),
        );
        use_effect_with(identity, move |_| {
            *camera.borrow_mut() = Camera::new(base);
            Camera::paint(&camera, &svg, &limits);
            move || {
                let (frame, drag) = {
                    let mut state = camera.borrow_mut();
                    (state.frame.clone(), state.drag.take())
                };
                frame.cancel();
                drop(drag);
            }
        });
    }
    let zoom = |multiplier: f64| {
        let camera = camera.clone();
        let svg = svg.clone();
        let limits = limits.clone();
        Callback::from(move |_: MouseEvent| {
            camera
                .borrow_mut()
                .viewport
                .zoom_at(multiplier, MapPoint { x: 0.0, y: 0.0 });
            Camera::paint(&camera, &svg, &limits);
        })
    };
    let on_zoom_in = zoom(1.25);
    let on_zoom_out = zoom(1.0 / 1.25);
    let on_reset = {
        let camera = camera.clone();
        let svg = svg.clone();
        let limits = limits.clone();
        Callback::from(move |_: MouseEvent| {
            let drag = {
                let mut state = camera.borrow_mut();
                state.viewport = MapViewport::new(base);
                state.suppress_click = true;
                state.drag.take()
            };
            drop(drag);
            Camera::paint(&camera, &svg, &limits);
        })
    };
    let on_pointer_down = {
        let camera = camera.clone();
        Callback::from(move |event: PointerEvent| {
            if event.button() != 0 || camera.borrow().drag.is_some() {
                return;
            }
            let Some(target) = event
                .target()
                .and_then(|target| target.dyn_into::<Element>().ok())
            else {
                return;
            };
            if let Err(error) = target.set_pointer_capture(event.pointer_id()) {
                log::warn!("Could not capture map pointer: {error:?}");
                return;
            }
            let point = MapPoint {
                x: f64::from(event.client_x()),
                y: f64::from(event.client_y()),
            };
            let mut state = camera.borrow_mut();
            state.drag = Some(CapturedDrag {
                gesture: DragGesture::new(event.pointer_id(), point),
                target,
            });
            state.suppress_click = false;
        })
    };
    let on_pointer_move = {
        let camera = camera.clone();
        let svg = svg.clone();
        let limits = limits.clone();
        Callback::from(move |event: PointerEvent| {
            let Some(element) = svg.cast::<Element>() else {
                return;
            };
            {
                let mut state = camera.borrow_mut();
                let Some(active) = state.drag.as_mut() else {
                    return;
                };
                if active.gesture.pointer_id != event.pointer_id() {
                    return;
                }
                let point = MapPoint {
                    x: f64::from(event.client_x()),
                    y: f64::from(event.client_y()),
                };
                let delta = active.gesture.advance(point);
                if !active.gesture.moved {
                    return;
                }
                state.suppress_click = true;
                let rect = element.get_bounding_client_rect();
                state.viewport.pan_by(delta, rect.width(), rect.height());
            }
            Camera::paint(&camera, &svg, &limits);
        })
    };
    let end_pointer = |cancelled: bool| {
        let camera = camera.clone();
        Callback::from(move |event: PointerEvent| {
            let drag = {
                let mut state = camera.borrow_mut();
                if state
                    .drag
                    .as_ref()
                    .is_none_or(|active| active.gesture.pointer_id != event.pointer_id())
                {
                    return;
                }
                let moved = state.drag.as_mut().is_some_and(|active| {
                    active.gesture.advance(MapPoint {
                        x: f64::from(event.client_x()),
                        y: f64::from(event.client_y()),
                    });
                    active.gesture.moved
                });
                if cancelled || moved {
                    state.suppress_click = true;
                }
                state.drag.take()
            };
            drop(drag);
        })
    };
    let on_pointer_end = end_pointer(false);
    let on_pointer_cancel = end_pointer(true);
    {
        let camera = camera.clone();
        let svg = svg.clone();
        let limits = limits.clone();
        use_effect_with((), move |_| {
            let listener = svg.cast::<Element>().map(|element| {
                EventListener::new_with_options(
                    &element,
                    "wheel",
                    EventListenerOptions::enable_prevent_default(),
                    move |event| {
                        let Some(event) = event.dyn_ref::<WheelEvent>() else {
                            return;
                        };
                        let Some(element) = svg.cast::<Element>() else {
                            return;
                        };
                        let rect = element.get_bounding_client_rect();
                        if rect.width() <= 0.0 || rect.height() <= 0.0 {
                            return;
                        }
                        event.prevent_default();
                        let Some(delta) =
                            wheel_delta_pixels(event.delta_y(), event.delta_mode(), rect.height())
                        else {
                            return;
                        };
                        {
                            let mut state = camera.borrow_mut();
                            let point = MapPoint {
                                x: f64::from(event.client_x()) - rect.left(),
                                y: f64::from(event.client_y()) - rect.top(),
                            };
                            let Some(cursor) = state.viewport.cursor_in_viewbox(
                                point,
                                rect.width(),
                                rect.height(),
                            ) else {
                                return;
                            };
                            state.viewport.zoom_at((-delta * 0.0012).exp(), cursor);
                        }
                        Camera::paint(&camera, &svg, &limits);
                    },
                )
            });
            move || drop(listener)
        });
    }
    let on_click_select = {
        let camera = camera.clone();
        use_callback(props.on_select.clone(), move |id: String, on_select| {
            let suppressed = take(&mut camera.borrow_mut().suppress_click);
            if !suppressed {
                on_select.emit(id);
            }
        })
    };
    let indices_by_id: HashMap<&str, usize> = props
        .map
        .regions
        .iter()
        .enumerate()
        .map(|(index, region)| (region.id.as_str(), index))
        .collect();
    let paths = regions
        .into_iter()
        .enumerate()
        .filter_map(|(display_index, region)| {
            let index = *indices_by_id.get(region.id.as_str())?;
            let state = RegionVisualState::for_region(
                props.correct_id.as_ref() == Some(&region.id),
                props.selected_id.as_ref() == Some(&region.id),
                props.highlighted,
                props.reveal_names,
            );
            Some(html! {
                <MapRegionPath
                    key={region.id.clone()}
                    dataset={props.map.clone()}
                    index={index}
                    display_index={display_index + 1}
                    state={state}
                    reveal_names={props.reveal_names}
                    disabled={props.disabled}
                    on_click_select={on_click_select.clone()}
                    on_keyboard_select={props.on_select.clone()}
                />
            })
        })
        .collect::<Html>();
    html! {
        <section
            class="absolute inset-0 overflow-hidden bg-surface"
            data-province-map=""
        >
            <div class="pointer-events-none absolute bottom-4 left-4 z-10">
                <span class="sr-only">{"Use the mouse wheel to zoom and drag to pan the map."}</span>
                <div
                    class="pointer-events-auto flex flex-col gap-1"
                    aria-label="Map navigation controls"
                    data-province-map-controls=""
                >
                    <IconButton
                        label="Zoom in"
                        title="Zoom in"
                        disabled={limits.0}
                        on_click={on_zoom_in}
                        class="grid size-9 place-items-center rounded-lg border border-line bg-raised text-ink disabled:opacity-40"
                        icon={IconData::LUCIDE_PLUS}
                        width="17px"
                        height="17px"
                    />
                    <IconButton
                        label="Zoom out"
                        title="Zoom out"
                        disabled={limits.1}
                        on_click={on_zoom_out}
                        class="grid size-9 place-items-center rounded-lg border border-line bg-raised text-ink disabled:opacity-40"
                        icon={IconData::LUCIDE_MINUS}
                        width="17px"
                        height="17px"
                    />
                    <IconButton
                        label="Reset map view"
                        title="Reset map view"
                        on_click={on_reset}
                        class="grid size-9 place-items-center rounded-lg border border-line bg-raised text-ink"
                        icon={IconData::LUCIDE_MAXIMIZE}
                        width="17px"
                        height="17px"
                    />
                </div>
            </div>
            <svg
                ref={svg}
                viewBox={MapViewport::new(base).view_box()}
                role="group"
                aria-label={if props.parent_picker { "Select a province to explore its divisions" } else if props.disabled { "Administrative region map" } else { "Select an administrative region on the map" }}
                class="block h-full w-full touch-none select-none cursor-theme-grab active:cursor-theme-grabbing"
                preserveAspectRatio="xMidYMid meet"
                onpointerdown={on_pointer_down}
                onpointermove={on_pointer_move}
                onpointerup={on_pointer_end}
                onpointercancel={on_pointer_cancel.clone()}
                onlostpointercapture={on_pointer_cancel}
            >
                {paths}
            </svg>

        </section>
    }
}
