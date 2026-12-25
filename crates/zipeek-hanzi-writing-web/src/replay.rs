use yew::prelude::*;
use zipeek_application::preferences::HanziAnimationSpeed;
use zipeek_handwriting::Stroke;

pub fn replay_median_path(stroke: &Stroke) -> Option<String> {
    let mut points = stroke.points.iter();
    let first = points.next()?;
    let mut path = format!("M {:.2} {:.2}", first.x * 1024.0, 900.0 - first.y * 1024.0);
    for point in points {
        path.push_str(&format!(
            " L {:.2} {:.2}",
            point.x * 1024.0,
            900.0 - point.y * 1024.0
        ));
    }
    Some(path)
}

#[derive(Properties, PartialEq)]
pub struct StrokeReplayProps {
    pub paths: Vec<String>,
    pub strokes: Vec<Stroke>,
    pub namespace: AttrValue,
    pub speed: HanziAnimationSpeed,
    #[prop_or_default]
    pub start: usize,
    #[prop_or(AttrValue::from("var(--hanzi-board-cue)"))]
    pub fill: AttrValue,
}

#[function_component(StrokeReplay)]
pub fn stroke_replay(props: &StrokeReplayProps) -> Html {
    html! {
        <g style={format!("--hanzi-replay-duration: {}ms", props.speed.reveal_duration_ms())}>
            {for props.paths.iter().enumerate().skip(props.start).map(|(index, outline)| {
                let id = format!("{}-{index}", props.namespace);
                let path = props.strokes.get(index).and_then(replay_median_path);
                let delay = (index - props.start) * props.speed.stroke_interval_ms();
                html! {
                    <g key={index}>
                        if let Some(path) = path {
                            <mask
                                id={id.clone()}
                                maskUnits="userSpaceOnUse"
                                maskContentUnits="userSpaceOnUse"
                                style="mask-type: alpha"
                                x="0"
                                y="-124"
                                width="1024"
                                height="1024"
                            >
                                <path
                                    d={path}
                                    stroke="white"
                                    stroke-width="200"
                                    fill="none"
                                    stroke-linecap="round"
                                    stroke-linejoin="round"
                                    pathLength="100"
                                    stroke-dasharray="100"
                                    stroke-dashoffset="100"
                                    opacity="0"
                                    class="hanzi-replay-mask"
                                    style={format!("animation-delay: {delay}ms")}
                                />
                            </mask>
                            <path
                                d={outline.clone()}
                                fill={props.fill.clone()}
                                mask={format!("url(#{id})")}
                                data-replay-outline={index.to_string()}
                            />
                        }
                    </g>
                }
            })}
        </g>
    }
}
