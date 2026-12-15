use super::canvas::normalized_pointer;
use std::{cell::RefCell, rc::Rc};
use web_sys::window as browser_window;
use web_sys::{HtmlCanvasElement, PointerEvent};
use yew::prelude::*;
use zipeek_hanzi_writing::practice::WritingAction;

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
struct ActivePointer {
    id: i32,
    geometry: CanvasGeometry,
}

#[derive(Clone, Default)]
pub struct CanvasCapture {
    active: Rc<RefCell<Option<ActivePointer>>>,
}

impl CanvasCapture {
    fn release(canvas: &HtmlCanvasElement, pointer: i32) {
        if canvas.has_pointer_capture(pointer) {
            let _ = canvas.release_pointer_capture(pointer);
        }
    }

    pub fn cancel(&self, canvas: &HtmlCanvasElement, dispatch: &Callback<WritingAction>) {
        let active = self.active.borrow_mut().take();
        if let Some(active) = active {
            dispatch.emit(WritingAction::Cancel {
                pointer: i64::from(active.id),
            });
            Self::release(canvas, active.id);
        }
    }

    fn valid(
        &self,
        canvas: &HtmlCanvasElement,
        dispatch: &Callback<WritingAction>,
        pointer: i32,
    ) -> bool {
        let active = *self.active.borrow();
        let Some(active) = active.filter(|active| active.id == pointer) else {
            return false;
        };
        if !canvas.has_pointer_capture(pointer) || active.geometry != CanvasGeometry::read(canvas) {
            self.cancel(canvas, dispatch);
            return false;
        }
        true
    }
}

pub struct CanvasPointerHandlers {
    pub down: Callback<PointerEvent>,
    pub move_pointer: Callback<PointerEvent>,
    pub up: Callback<PointerEvent>,
    pub cancel: Callback<PointerEvent>,
}

impl CanvasCapture {
    pub fn handlers(
        &self,
        canvas: NodeRef,
        dispatch: Callback<WritingAction>,
        enabled: bool,
    ) -> CanvasPointerHandlers {
        let capture = self.clone();
        let down = {
            let canvas = canvas.clone();
            let dispatch = dispatch.clone();
            let capture = capture.clone();
            Callback::from(move |event: PointerEvent| {
                if !enabled
                    || !event.is_primary()
                    || event.button() != 0
                    || capture.active.borrow().is_some()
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
                *capture.active.borrow_mut() = Some(ActivePointer {
                    id: event.pointer_id(),
                    geometry: CanvasGeometry::read(&element),
                });
                event.prevent_default();
                dispatch.emit(WritingAction::Begin {
                    pointer: i64::from(event.pointer_id()),
                    point,
                });
            })
        };
        let move_pointer = {
            let canvas = canvas.clone();
            let dispatch = dispatch.clone();
            let capture = capture.clone();
            Callback::from(move |event: PointerEvent| {
                let Some(element) = canvas.cast::<HtmlCanvasElement>() else {
                    return;
                };
                if !capture.valid(&element, &dispatch, event.pointer_id()) {
                    return;
                }
                let Some(point) = normalized_pointer(&event, &element) else {
                    return;
                };
                event.prevent_default();
                dispatch.emit(WritingAction::Move {
                    pointer: i64::from(event.pointer_id()),
                    point,
                });
            })
        };
        let up = {
            let canvas = canvas.clone();
            let dispatch = dispatch.clone();
            let capture = capture.clone();
            Callback::from(move |event: PointerEvent| {
                let Some(element) = canvas.cast::<HtmlCanvasElement>() else {
                    return;
                };
                if !capture.valid(&element, &dispatch, event.pointer_id()) {
                    return;
                }
                let point = normalized_pointer(&event, &element);
                capture.active.borrow_mut().take();
                event.prevent_default();
                dispatch.emit(WritingAction::Finish {
                    pointer: i64::from(event.pointer_id()),
                    point,
                });
                Self::release(&element, event.pointer_id());
            })
        };
        let cancel = Callback::from(move |event: PointerEvent| {
            let active = *capture.active.borrow();
            if active.is_some_and(|active| active.id == event.pointer_id()) {
                if let Some(element) = canvas.cast::<HtmlCanvasElement>() {
                    capture.cancel(&element, &dispatch);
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
}
