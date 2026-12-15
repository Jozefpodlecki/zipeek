use js_sys::Array;
use web_sys::window as browser_window;

use wasm_bindgen::JsCast;
use yew::prelude::*;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, PointerEvent};
use zipeek_handwriting::{CanvasTransform, InkCapture, Point, Stroke};

pub fn normalized_pointer(event: &PointerEvent, canvas: &HtmlCanvasElement) -> Option<Point> {
    let bounds = canvas.get_bounding_client_rect();
    let origin = Point::new(bounds.left(), bounds.top()).ok()?;
    let coordinate = Point::new(f64::from(event.client_x()), f64::from(event.client_y())).ok()?;
    let transform = CanvasTransform::new(
        origin,
        bounds.width(),
        bounds.height(),
        f64::from(canvas.width()),
        f64::from(canvas.height()),
    )
    .ok()?;
    Some(transform.client_to_normalized(coordinate))
}

fn render_stroke(context: &CanvasRenderingContext2d, points: &[Point], width: f64, height: f64) {
    let Some(first) = points.first() else {
        return;
    };
    context.begin_path();
    context.move_to(first.x * width, first.y * height);
    if points.len() == 1 {
        context.line_to(first.x * width + 0.01, first.y * height + 0.01);
    } else {
        for point in &points[1..] {
            context.line_to(point.x * width, point.y * height);
        }
    }
    context.stroke();
}

pub fn paint(canvas: &HtmlCanvasElement, ink: &InkCapture) {
    let Some(context) = canvas
        .get_context("2d")
        .ok()
        .flatten()
        .and_then(|context| context.dyn_into::<CanvasRenderingContext2d>().ok())
    else {
        return;
    };
    let width = f64::from(canvas.width());
    let height = f64::from(canvas.height());
    context.clear_rect(0.0, 0.0, width, height);
    let style =
        browser_window().and_then(|window| window.get_computed_style(canvas).ok().flatten());
    let color = |property: &str, fallback: &str| {
        style
            .as_ref()
            .and_then(|style| style.get_property_value(property).ok())
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| fallback.to_owned())
    };
    context.set_stroke_style_str(&color("--hanzi-board-guide", "#64748b"));
    context.set_line_width(1.0);
    context
        .set_line_dash(&Array::of2(&6.into(), &7.into()))
        .ok();
    context.begin_path();
    context.move_to(width / 2.0, 0.0);
    context.line_to(width / 2.0, height);
    context.move_to(0.0, height / 2.0);
    context.line_to(width, height / 2.0);
    context.stroke();
    context.set_line_dash(&Array::new()).ok();
    context.set_stroke_style_str(&color("--hanzi-board-ink", "#475569"));
    context.set_line_width((width * 0.025).max(4.0));
    context.set_line_cap("round");
    context.set_line_join("round");
    for Stroke { points } in ink.strokes() {
        render_stroke(&context, points, width, height);
    }
    if let Some(points) = ink.active_points() {
        render_stroke(&context, points, width, height);
    }
}

#[hook]
pub fn use_writing_canvas<R: PartialEq + 'static>(
    canvas: NodeRef,
    ink: InkCapture,
    resize_epoch: u64,
    device_pixel_ratio: f64,
    refresh: R,
) {
    use_effect_with(
        (ink, resize_epoch, device_pixel_ratio, refresh),
        move |(ink, _, dpr, _)| {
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
