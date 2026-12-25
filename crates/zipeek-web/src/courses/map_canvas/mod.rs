use wasm_bindgen::JsCast;
mod controller;
mod gesture;
mod keyboard;
mod rendering;

use controller::use_map_controller;
use gesture::{Gesture, set_panning};
use keyboard::{directional_neighbor, reveal_keyboard_feature};
use rendering::project_selection;
use zipeek_ui::button::IconButton;

use crate::courses::map::WorldMapProps;
use web_sys::FocusOptions;
use zipeek_browser::events::ElementResizeObserver;
use zipeek_browser::world_artwork::*;

use gloo::events::{EventListener, EventListenerOptions};
use web_sys::{Element, HtmlElement, WheelEvent};
use yew::prelude::*;
use yew_icons::IconData;

use crate::courses::illumination::*;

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
    let controller = use_map_controller(host.clone());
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
        let controller = controller.clone();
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
                controller.paint_now();
            }
            let resize_controller = controller.clone();
            let observer = match ElementResizeObserver::new(move || {
                resize_controller.schedule_paint();
            }) {
                Ok(observer) => Some(observer),
                Err(error) => {
                    log::warn!("Could not observe map viewport: {error:?}");
                    None
                }
            };
            if let (Some(observer), Some(element)) = (&observer, &element) {
                observer.observe(element);
            }
            controller.schedule_paint();
            move || {
                drop(observer);
                controller.cancel_pending();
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
                    project_selection(&element, features, selected.as_ref(), *index);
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
        let controller = controller.clone();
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
                        controller.wheel(event);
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
        let controller = controller.clone();
        Callback::from(move |event: PointerEvent| {
            controller.move_pointer(&mut gesture.borrow_mut(), &event);
        })
    };
    let up = {
        let gesture = gesture.clone();
        let host = host.clone();
        let select = props.on_select.clone();
        Callback::from(move |event: PointerEvent| {
            let result = gesture.borrow_mut().finish(event.pointer_id());
            if gesture.borrow().is_idle() {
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
            if gesture.borrow().is_idle() {
                set_panning(&host, false);
            }
        })
    };
    let double_click = {
        let controller = controller.clone();
        Callback::from(move |event: MouseEvent| {
            controller.zoom_at(
                1.5,
                f64::from(event.client_x()),
                f64::from(event.client_y()),
            );
        })
    };
    let keyboard = {
        let active = active.clone();
        let select = props.on_select.clone();
        let enabled = enabled.clone();
        let host = host.clone();
        let controller = controller.clone();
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
                reveal_keyboard_feature(&host, &controller, &enabled[next]);
            }
            event.prevent_default();
        })
    };
    let zoom_button = |factor: f64| {
        let controller = controller.clone();
        Callback::from(move |_: MouseEvent| controller.zoom_center(factor))
    };
    let active_id = enabled.get(*active).map(|feature| feature.id.to_string());
    html! {
        <>
            <div
                ref={host.clone()}
                class={MAP_CLASSES}
                data-component="courses-map"
                role="listbox"
                tabindex="0"
                aria-label="World locations"
                aria-activedescendant={active_id}
                onkeydown={keyboard}
                onpointerdown={down}
                onpointermove={motion}
                onpointerup={up}
                onpointercancel={cancel.clone()}
                onlostpointercapture={cancel}
                ondblclick={double_click}
            />
            <div class="absolute bottom-3 left-3 flex gap-1 rounded-lg border border-line bg-surface p-1">
                {for [(IconData::LUCIDE_PLUS, "Zoom in", 1.25), (IconData::LUCIDE_MINUS, "Zoom out", 0.8), (IconData::LUCIDE_MAXIMIZE, "Fit map", 0.0)].into_iter().map(|(icon, label, factor)| html! {
                    <IconButton
                        label={label}
                        title={label}
                        class={CONTROL_CLASSES}
                        on_click={zoom_button(factor)}
                        icon={icon}
                        width="18px"
                        height="18px"
                    />
                })}
            </div>
        </>
    }
}
