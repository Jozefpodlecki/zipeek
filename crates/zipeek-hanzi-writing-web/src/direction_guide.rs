use zipeek_application::practice::WritingGuidance;
use zipeek_handwriting::Point;

use yew::prelude::*;
use zipeek_handwriting::Stroke;

const VIEWBOX_SIDE: f64 = 1024.0;

pub fn median_path(stroke: &Stroke) -> Option<String> {
    let mut points = stroke.points.iter();
    let first = points.next()?;
    let mut path = format!(
        "M {:.2} {:.2}",
        first.x * VIEWBOX_SIDE,
        first.y * VIEWBOX_SIDE
    );
    for point in points {
        path.push_str(&format!(
            " L {:.2} {:.2}",
            point.x * VIEWBOX_SIDE,
            point.y * VIEWBOX_SIDE
        ));
    }
    Some(path)
}

fn preview_endpoint(stroke: &Stroke, fraction: f64) -> Option<Point> {
    let first = stroke.points.first()?;
    let total = stroke
        .points
        .windows(2)
        .map(|pair| (pair[1].x - pair[0].x).hypot(pair[1].y - pair[0].y))
        .sum::<f64>();
    if total <= f64::EPSILON {
        return None;
    }
    let mut remaining = total * fraction.clamp(0.0, 0.5);
    for pair in stroke.points.windows(2) {
        let distance = (pair[1].x - pair[0].x).hypot(pair[1].y - pair[0].y);
        if distance <= f64::EPSILON {
            continue;
        }
        if remaining <= distance {
            let ratio = remaining / distance;
            return Point::new(
                pair[0].x + (pair[1].x - pair[0].x) * ratio,
                pair[0].y + (pair[1].y - pair[0].y) * ratio,
            )
            .ok();
        }
        remaining -= distance;
    }
    Some(*stroke.points.last().unwrap_or(first))
}

fn partial_stroke_path(stroke: &Stroke, fraction: f64) -> Option<String> {
    let first = stroke.points.first()?;
    let total = stroke
        .points
        .windows(2)
        .map(|pair| (pair[1].x - pair[0].x).hypot(pair[1].y - pair[0].y))
        .sum::<f64>();
    if total <= f64::EPSILON {
        return None;
    }
    let mut remaining = total * fraction.clamp(0.0, 0.5);
    let mut path = format!(
        "M {:.2} {:.2}",
        first.x * VIEWBOX_SIDE,
        first.y * VIEWBOX_SIDE
    );
    for pair in stroke.points.windows(2) {
        let distance = (pair[1].x - pair[0].x).hypot(pair[1].y - pair[0].y);
        if distance <= f64::EPSILON {
            continue;
        }
        let ratio = (remaining / distance).min(1.0);
        let x = pair[0].x + (pair[1].x - pair[0].x) * ratio;
        let y = pair[0].y + (pair[1].y - pair[0].y) * ratio;
        path.push_str(&format!(
            " L {:.2} {:.2}",
            x * VIEWBOX_SIDE,
            y * VIEWBOX_SIDE
        ));
        remaining -= distance * ratio;
        if remaining <= f64::EPSILON {
            break;
        }
    }
    Some(path)
}

#[derive(Properties, PartialEq)]
pub struct DirectionGuideProps {
    pub stroke: Stroke,
    pub stroke_index: usize,
    pub rejection_count: usize,
    pub guidance: WritingGuidance,
}

#[function_component(DirectionGuide)]
pub fn direction_guide(props: &DirectionGuideProps) -> Html {
    let Some(start) = props.stroke.points.first() else {
        return Html::default();
    };
    let fraction = match props.rejection_count {
        0 => 0.25,
        1 => 0.35,
        _ => 0.5,
    };
    let Some(path) = partial_stroke_path(&props.stroke, fraction) else {
        return Html::default();
    };
    let endpoint = preview_endpoint(&props.stroke, fraction).unwrap_or(*start);
    let show_path = props.guidance == WritingGuidance::FullGuide;
    html! {
        <g
            data-hanzi-direction-guide=""
            data-hanzi-guide-stroke={props.stroke_index.to_string()}
            data-hanzi-hint-fraction={fraction.to_string()}
        >
            if show_path {
                <path
                    data-hanzi-stroke-preview=""
                    d={path.clone()}
                    fill="none"
                    stroke="var(--hanzi-board-cue)"
                    stroke-opacity="0.45"
                    stroke-width="14"
                    stroke-linecap="round"
                    stroke-linejoin="round"
                />
                <path
                    data-hanzi-direction-motion=""
                    d={path}
                    fill="none"
                    stroke="var(--hanzi-board-cue)"
                    stroke-width="10"
                    stroke-linecap="round"
                    stroke-linejoin="round"
                    pathLength="100"
                    stroke-dasharray="12 88"
                    class="hanzi-direction-motion"
                />
                <circle
                    cx={(endpoint.x * VIEWBOX_SIDE).to_string()}
                    cy={(endpoint.y * VIEWBOX_SIDE).to_string()}
                    r="4"
                    fill="var(--hanzi-board-cue)"
                    opacity="0.6"
                />
            }
            <circle
                data-hanzi-next-stroke-start=""
                cx={(start.x * VIEWBOX_SIDE).to_string()}
                cy={(start.y * VIEWBOX_SIDE).to_string()}
                r="22"
                fill="none"
                stroke="var(--hanzi-board-cue)"
                stroke-width="5"
                class="hanzi-start-ring"
            />
            <circle
                cx={(start.x * VIEWBOX_SIDE).to_string()}
                cy={(start.y * VIEWBOX_SIDE).to_string()}
                r="11"
                fill="var(--hanzi-board-cue)"
            />
        </g>
    }
}
