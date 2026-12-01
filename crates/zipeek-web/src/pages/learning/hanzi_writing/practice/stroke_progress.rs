use super::stroke_loading::StrokeStudy;
use crate::preferences::HanziAnimationSpeed;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub(super) struct StrokeProgressProps {
    pub study: Option<Result<StrokeStudy, String>>,
    pub replay_epoch: Option<u64>,
    pub speed: HanziAnimationSpeed,
}

#[function_component(StrokeProgress)]
pub(super) fn stroke_progress(props: &StrokeProgressProps) -> Html {
    let Some(Ok(study)) = &props.study else { return Html::default(); };
    let session = &study.session;
    let total = session.total();
    let completed = session.completed();
    let replaying = props.replay_epoch.is_some();
    let interval = props.speed.stroke_interval_ms();
    html! {
        <div class="space-y-2" data-hanzi-training-progress="">
            <div
                class="flex items-center justify-between gap-3 text-xs text-muted"
                aria-live="off"
            >
                <span>{if replaying { String::new() } else { format!("{completed} / {total} strokes") }}</span>
                if !replaying {
                    <span>{format!("{} mistakes", session.mistakes())}</span>
                }
            </div>
            <div
                class="flex h-3.5 gap-[3px] overflow-hidden rounded-md"
                role="progressbar"
                aria-label={if replaying { "Stroke order demonstration" } else { "Completed handwritten strokes" }}
                aria-valuemin="0"
                aria-valuemax={total.to_string()}
                aria-valuenow={if replaying { None } else { Some(completed.to_string()) }}
                aria-valuetext={if replaying { "Demonstration in progress".to_owned() } else { format!("{completed} of {total} strokes completed, {} mistakes", session.mistakes()) }}
            >
                {for (0..total).map(|index| {
                    let errors = session.mistakes_per_stroke().get(index).copied().unwrap_or(0);
                    let assisted = index < completed && session.progress_scores()[index].is_none();
                    let status = if index < completed {
                        if errors > 0 { "mistake" } else if assisted { "assisted" } else { "clean" }
                    } else if index == completed { "active" } else { "pending" };
                    let label = if replaying {
                        format!("Demonstration stroke {} of {total}", index + 1)
                    } else if index < completed {
                        format!("Stroke {}: completed{}{}", index + 1,
                            if assisted { " with assistance" } else { "" },
                            if errors > 0 { format!(", {errors} mistake(s)") } else { String::new() })
                    } else if index == completed {
                        format!("Stroke {}: current, {errors} mistake(s)", index + 1)
                    } else {
                        format!("Stroke {}: not started", index + 1)
                    };
                    let delay = index.saturating_mul(interval);
                    let segment_style = if replaying {
                        format!("--hanzi-segment-delay: {delay}ms; --hanzi-segment-duration: {}ms", props.speed.reveal_duration_ms())
                    } else { String::new() };
                    html! {
                        <div
                            key={index}
                            class={classes!(
                                "relative", "min-w-0", "flex-1", "overflow-hidden", "rounded-[3px]",
                                "bg-raised", "border", "border-line/40",
                                (status == "active" && !replaying).then_some("ring-1"),
                                (status == "active" && !replaying).then_some("ring-inset"),
                                (status == "active" && !replaying).then_some("ring-accent/70"),
                            )}
                            data-stroke-state={if replaying { "replay" } else { status }}
                            aria-label={label.clone()}
                            title={label}
                            style={segment_style}
                        >
                            if replaying {
                                <div class="hanzi-stroke-replay-fill absolute inset-0 bg-accent" />
                            } else if index < completed {
                                <div class={classes!("absolute", "inset-0",
                                    if errors > 0 { "hanzi-stroke-mistake-fill" }
                                    else { "bg-accent" },
                                    assisted.then_some("hanzi-stroke-assisted-fill"),
                                )}/>
                            } else if index == completed {
                                <div class="absolute inset-0 bg-accent/20"/>
                            }
                        </div>
                    }
                })}
            </div>
        </div>
    }
}
