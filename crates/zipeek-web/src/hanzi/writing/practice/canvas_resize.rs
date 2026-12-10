use zipeek_browser::events::ElementResizeObserver;
use std::{cell::Cell, rc::Rc};

use gloo::events::EventListener;
use web_sys::{HtmlCanvasElement, Window};
use yew::prelude::*;

use super::canvas_input::{CanvasCapture, CanvasGeometry, cancel_capture};
use super::controller::WritingState;

#[hook]
pub fn use_canvas_resize(
    window: Window,
    canvas: NodeRef,
    state: UseReducerHandle<WritingState>,
    capture: CanvasCapture,
) -> u64 {
    let epoch = use_state(|| 0_u64);
    let counter = use_mut_ref(|| 0_u64);
    {
        let epoch = epoch.clone();
        use_effect_with((), move |_| {
            let previous = Cell::new(
                canvas
                    .cast::<HtmlCanvasElement>()
                    .map(|element| CanvasGeometry::read(&element)),
            );
            let observed_canvas = canvas.clone();
            let on_resize = Rc::new(move || {
                let Some(element) = canvas.cast::<HtmlCanvasElement>() else {
                    return;
                };
                let next = CanvasGeometry::read(&element);
                if previous.replace(Some(next)) == Some(next) {
                    return;
                }
                cancel_capture(&element, &state, &capture);
                let mut revision = counter.borrow_mut();
                *revision = revision.wrapping_add(1);
                epoch.set(*revision);
            });
            let window_callback = on_resize.clone();
            let listener = EventListener::new(&window, "resize", move |_| window_callback());
            let observer = ElementResizeObserver::new(move || on_resize()).ok();
            if let (Some(observer), Some(element)) =
                (&observer, observed_canvas.cast::<HtmlCanvasElement>())
            {
                observer.observe(&element);
            }
            move || {
                drop(observer);
                drop(listener);
            }
        });
    }
    *epoch
}
