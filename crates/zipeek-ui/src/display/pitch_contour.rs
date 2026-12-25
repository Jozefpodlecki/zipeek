use std::fmt::Write;
use yew::prelude::*;

const MIN_HZ: f32 = 60.0;
const MAX_HZ: f32 = 500.0;
const LEFT: f32 = 32.0;
const TOP: f32 = 8.0;
const WIDTH: f32 = 300.0;
const HEIGHT: f32 = 84.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PitchScale {
    #[default]
    Hertz,
    RelativeSemitones {
        half_range: u32,
    },
}

impl PitchScale {
    fn bounds(self) -> (f32, f32) {
        match self {
            Self::Hertz => (MIN_HZ, MAX_HZ),
            Self::RelativeSemitones { half_range } => {
                let range = half_range.max(1) as f32;
                (-range, range)
            }
        }
    }

    fn ticks(self) -> Vec<f32> {
        match self {
            Self::Hertz => vec![60.0, 200.0, 350.0, 500.0],
            Self::RelativeSemitones { .. } => {
                let (_, range) = self.bounds();
                vec![-range, -range / 2.0, 0.0, range / 2.0, range]
            }
        }
    }

    fn unit(self) -> &'static str {
        match self {
            Self::Hertz => "hertz",
            Self::RelativeSemitones { .. } => "semitones relative to the recording median",
        }
    }

    fn valid(self, value: Option<f32>) -> Option<f32> {
        let (min, max) = self.bounds();
        value.filter(|v| v.is_finite() && (min..=max).contains(v))
    }

    fn y_at(self, value: f32) -> f32 {
        let (min, max) = self.bounds();
        TOP + HEIGHT * (max - value) / (max - min)
    }
}

#[derive(Properties, PartialEq)]
pub struct PitchContourProps {
    pub label: AttrValue,

    pub points: Vec<(u32, Option<f32>)>,
    #[prop_or_default]
    pub scale: PitchScale,
    pub duration_ms: u32,

    pub time_extent_ms: u32,
    #[prop_or_default]
    pub actions: Html,
}

#[function_component(PitchContour)]
pub fn pitch_contour(props: &PitchContourProps) -> Html {
    let extent = props.time_extent_ms.max(props.duration_ms).max(1);
    let path = contour_path(&props.points, extent, props.scale);
    let summary = if path.is_empty() {
        format!("{}: no reliable pitch estimate", props.label)
    } else {
        let count = props
            .points
            .iter()
            .filter(|(_, hz)| props.scale.valid(*hz).is_some())
            .count();
        format!(
            "{}: {} pitch estimates, {} frames, {:.2} seconds; pitch in {}",
            props.label,
            count,
            props.points.len(),
            props.duration_ms as f32 / 1000.0,
            props.scale.unit()
        )
    };
    html! {
        <div
            class="min-w-0 space-y-1"
            data-component="pitch-contour"
        >
            <div class="flex flex-wrap items-center justify-between gap-2 text-sm">
                <span>{&props.label}</span>
                <div class="flex items-center gap-2">
                    <span
                        class="text-xs tabular-nums text-muted"
                    >
                        {format!("{:.2} s", props.duration_ms as f32 / 1000.0)}
                    </span>
                    {props.actions.clone()}
                </div>
            </div>
            <svg
                viewBox="0 0 340 114"
                role="img"
                aria-label={summary}
                class="h-28 w-full text-accent"
            >
                {for props.scale.ticks().into_iter().enumerate().map(|(index, value)| {
                    let y = props.scale.y_at(value).to_string();
                    let is_baseline = matches!(props.scale, PitchScale::RelativeSemitones { .. }) && value == 0.0;
                    let label = if value > 0.0 && matches!(props.scale, PitchScale::RelativeSemitones { .. }) {
                        format!("+{value}")
                    } else {
                        format!("{value}")
                    };
                    html! {
                        <g key={index.to_string()}>
                            <line
                                x1={LEFT.to_string()}
                                x2={(LEFT + WIDTH).to_string()}
                                y1={y.clone()}
                                y2={y.clone()}
                                stroke="currentColor"
                                stroke-opacity={if is_baseline { "0.5" } else { "0.17" }}
                            />
                            <text
                                x="27"
                                y={y}
                                dy="3"
                                font-size="9"
                                text-anchor="end"
                                fill="currentColor"
                            >
                                {label}
                            </text>
                        </g>
                    }
                })}
                <path
                    d={path.clone()}
                    fill="none"
                    stroke="currentColor"
                    stroke-width="1.8"
                    stroke-linecap="round"
                    stroke-linejoin="round"
                />
                <text
                    x={LEFT.to_string()}
                    y="106"
                    font-size="9"
                    fill="currentColor"
                >{"0 s"}</text>
                <text
                    x={(LEFT + WIDTH).to_string()}
                    y="106"
                    font-size="9"
                    text-anchor="end"
                    fill="currentColor"
                >
                    {format!("{:.2} s", extent as f32 / 1000.0)}
                </text>
            </svg>
            if path.is_empty() {
                <p class="text-xs text-muted">{"No reliable pitch detected."}</p>
            }
        </div>
    }
}

fn contour_path(points: &[(u32, Option<f32>)], extent_ms: u32, scale: PitchScale) -> String {
    let mut result = String::new();
    let mut connected = false;
    for &(time, hz) in points {
        let Some(hz) = scale
            .valid(hz)
            .filter(|_| time <= extent_ms && extent_ms > 0)
        else {
            connected = false;
            continue;
        };
        let x = LEFT + WIDTH * time as f32 / extent_ms as f32;
        let y = scale.y_at(hz);
        if connected {
            let _ = write!(result, " L{x:.2} {y:.2}");
        } else {
            let _ = write!(result, " M{x:.2} {y:.2} L{x:.2} {y:.2}");
        }
        connected = true;
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relative_axis_supports_negative_and_zero_estimates() {
        let scale = PitchScale::RelativeSemitones { half_range: 6 };
        assert_eq!(scale.y_at(0.0), TOP + HEIGHT / 2.0);
        let path = contour_path(
            &[
                (20, Some(-3.0)),
                (60, Some(0.0)),
                (100, None),
                (140, Some(4.0)),
            ],
            160,
            scale,
        );
        assert_eq!(path.matches('M').count(), 2);
        assert!(scale.valid(Some(-7.0)).is_none());
        assert_eq!(scale.valid(Some(0.0)), Some(0.0));
    }

    #[test]
    fn missing_and_invalid_estimates_break_the_path() {
        let points = [
            (20, Some(100.0)),
            (60, None),
            (100, Some(200.0)),
            (140, Some(f32::NAN)),
            (180, Some(300.0)),
        ];
        let path = contour_path(&points, 200, PitchScale::Hertz);
        assert_eq!(path.matches('M').count(), 3);
        assert!(!path.contains("NaN"));
        assert!(contour_path(&[(20, None)], 40, PitchScale::Hertz).is_empty());
        assert!(contour_path(&[(20, Some(100.0))], 0, PitchScale::Hertz).is_empty());
    }
}
