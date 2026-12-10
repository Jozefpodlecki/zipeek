use zipeek_hanzi_writing::practice::WritingAction;
use super::super::canvas::paint;
use super::{
    super::canvas::normalized_pointer,
    controller::WritingState,
};
use crate::appearance::{Preset, Theme};
use std::cell::RefCell;
use std::rc::Rc;
use web_sys::window as browser_window;
use web_sys::{HtmlCanvasElement, PointerEvent};
use yew::prelude::*;
use zipeek_hanzi_writing::InkCapture;

#[derive(Clone, Copy, PartialEq)]
pub struct CanvasGeometry {
    left: f64,
    top: f64,
    width: f64,
    height: f64,
    dpr: f64,
}

impl CanvasGeometry {
    pub fn read(canvas: &HtmlCanvasElement) -> Self {
        let bounds = canvas.get_bounding_client_rect();
        Self {
            left: bounds.left(),
            top: bounds.top(),
            width: bounds.width(),
            height: bounds.height(),
            dpr: browser_window().map_or(1.0, |window| window.device_pixel_ratio()),
        }
    }
}

#[derive(Clone, Copy)]
pub struct ActivePointer {
    id: i32,
    geometry: CanvasGeometry,
}

pub type CanvasCapture = Rc<RefCell<Option<ActivePointer>>>;

fn release(canvas: &HtmlCanvasElement, pointer: i32) {
    if canvas.has_pointer_capture(pointer) {
        let _ = canvas.release_pointer_capture(pointer);
    }
}

pub fn cancel_capture(
    canvas: &HtmlCanvasElement,
    state: &UseReducerHandle<WritingState>,
    capture: &CanvasCapture,
) {
    let active = capture.borrow_mut().take();
    if let Some(active) = active {
        state.dispatch(WritingAction::Cancel {
            pointer: i64::from(active.id),
        });
        release(canvas, active.id);
    }
}

fn valid_capture(
    canvas: &HtmlCanvasElement,
    state: &UseReducerHandle<WritingState>,
    capture: &CanvasCapture,
    pointer: i32,
) -> bool {
    let active = *capture.borrow();
    let Some(active) = active.filter(|active| active.id == pointer) else {
        return false;
    };
    if !canvas.has_pointer_capture(pointer) || active.geometry != CanvasGeometry::read(canvas) {
        cancel_capture(canvas, state, capture);
        return false;
    }
    true
}

pub struct CanvasPointerHandlers {
    pub down: Callback<PointerEvent>,
    pub move_pointer: Callback<PointerEvent>,
    pub up: Callback<PointerEvent>,
    pub cancel: Callback<PointerEvent>,
}

pub fn canvas_pointer_handlers(
    canvas: NodeRef,
    state: UseReducerHandle<WritingState>,
    enabled: bool,
    capture: CanvasCapture,
) -> CanvasPointerHandlers {
    let down = {
        let canvas = canvas.clone();
        let state = state.clone();
        let capture = capture.clone();
        Callback::from(move |event: PointerEvent| {
            if !enabled || !event.is_primary() || event.button() != 0 || capture.borrow().is_some()
            {
                return;
            }
            let Some(element) = canvas.cast::<HtmlCanvasElement>() else {
                return;
            };
            let Some(point) = normalized_pointer(&event, &element) else {
                return;
            };
            if element.set_pointer_capture(event.pointer_id()).is_err() {
                return;
            }
            *capture.borrow_mut() = Some(ActivePointer {
                id: event.pointer_id(),
                geometry: CanvasGeometry::read(&element),
            });
            event.prevent_default();
            state.dispatch(WritingAction::Begin {
                pointer: i64::from(event.pointer_id()),
                point,
            });
        })
    };
    let move_pointer = {
        let canvas = canvas.clone();
        let state = state.clone();
        let capture = capture.clone();
        Callback::from(move |event: PointerEvent| {
            let Some(element) = canvas.cast::<HtmlCanvasElement>() else {
                return;
            };
            if !valid_capture(&element, &state, &capture, event.pointer_id()) {
                return;
            }
            let Some(point) = normalized_pointer(&event, &element) else {
                return;
            };
            event.prevent_default();
            state.dispatch(WritingAction::Move {
                pointer: i64::from(event.pointer_id()),
                point,
            });
        })
    };
    let up = {
        let canvas = canvas.clone();
        let state = state.clone();
        let capture = capture.clone();
        Callback::from(move |event: PointerEvent| {
            let Some(element) = canvas.cast::<HtmlCanvasElement>() else {
                return;
            };
            if !valid_capture(&element, &state, &capture, event.pointer_id()) {
                return;
            }
            let point = normalized_pointer(&event, &element);
            capture.borrow_mut().take();
            event.prevent_default();
            state.dispatch(WritingAction::Finish {
                pointer: i64::from(event.pointer_id()),
                point,
            });
            release(&element, event.pointer_id());
        })
    };
    let cancel = Callback::from(move |event: PointerEvent| {
        let active = *capture.borrow();
        if active.is_some_and(|active| active.id == event.pointer_id()) {
            if let Some(element) = canvas.cast::<HtmlCanvasElement>() {
                cancel_capture(&element, &state, &capture);
            }
        }
    });
    CanvasPointerHandlers {
        down,
        move_pointer,
        up,
        cancel,
    }
}

#[hook]
pub fn use_writing_canvas(
    canvas: NodeRef,
    ink: InkCapture,
    resize_epoch: u64,
    device_pixel_ratio: f64,
    theme: Theme,
    preset: Preset,
) {
    use_effect_with(
        (ink, resize_epoch, device_pixel_ratio, theme, preset),
        move |(ink, _, dpr, _, _)| {
            if let Some(canvas) = canvas.cast::<HtmlCanvasElement>() {
                let bounds = canvas.get_bounding_client_rect();
                let side = (bounds.width().max(1.0) * *dpr).round() as u32;
                let side = side.clamp(1, 2048);
                if canvas.width() != side || canvas.height() != side {
                    canvas.set_width(side);
                    canvas.set_height(side);
                }
                paint(&canvas, ink);
            }
        },
    );
}
