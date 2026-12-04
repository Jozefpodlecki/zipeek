use super::super::canvas::paint;
use super::{
    super::canvas::normalized_pointer,
    controller::{WritingAction, WritingState},
};
use crate::appearance::Preset;
use crate::appearance::Theme;
use web_sys::{HtmlCanvasElement, PointerEvent};
use yew::prelude::*;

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
) -> CanvasPointerHandlers {
    let down = {
        let canvas = canvas.clone();
        let state = state.clone();
        Callback::from(move |event: PointerEvent| {
            if !enabled || !event.is_primary() || event.button() != 0 {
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
        Callback::from(move |event: PointerEvent| {
            let Some(element) = canvas.cast::<HtmlCanvasElement>() else {
                return;
            };
            if !element.has_pointer_capture(event.pointer_id()) {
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
        Callback::from(move |event: PointerEvent| {
            let Some(element) = canvas.cast::<HtmlCanvasElement>() else {
                return;
            };
            if !element.has_pointer_capture(event.pointer_id()) {
                return;
            }
            let point = normalized_pointer(&event, &element);
            event.prevent_default();
            state.dispatch(WritingAction::Finish {
                pointer: i64::from(event.pointer_id()),
                point,
            });
            if element.has_pointer_capture(event.pointer_id()) {
                let _ = element.release_pointer_capture(event.pointer_id());
            }
        })
    };
    let cancel = {
        let canvas = canvas.clone();
        let state = state.clone();
        Callback::from(move |event: PointerEvent| {
            state.dispatch(WritingAction::Cancel {
                pointer: i64::from(event.pointer_id()),
            });
            if let Some(element) = canvas.cast::<HtmlCanvasElement>() {
                if element.has_pointer_capture(event.pointer_id()) {
                    let _ = element.release_pointer_capture(event.pointer_id());
                }
            }
        })
    };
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
    ink: zipeek_hanzi_writing::InkCapture,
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
