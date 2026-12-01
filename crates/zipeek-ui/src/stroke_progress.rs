use yew::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StrokeState {
    Pending,
    Active,
    Clean,
    Mistake,
    Assisted,
}

#[derive(Clone, PartialEq, Eq)]
pub struct StrokeSegment {
    pub state: StrokeState,
    pub mistakes: usize,
    pub assisted: bool,
}

#[derive(Properties, PartialEq)]
pub struct StrokeProgressProps {
    pub segments: Vec<StrokeSegment>,
    pub completed: usize,
    pub mistakes: usize,
    pub replaying: bool,
    pub interval_ms: usize,
    pub duration_ms: usize,
}

#[function_component(StrokeProgress)]
pub fn stroke_progress(props: &StrokeProgressProps) -> Html {
    let total = props.segments.len();
    let completed = props.completed;
    html! {
        <div class="mx-auto w-full max-w-[560px] writing-desktop:w-[min(100%,67dvh,560px)] space-y-2" data-hanzi-training-progress="">
            <div class="flex h-2.5 gap-1.5" role="progressbar"
                aria-label={if props.replaying { "Stroke order demonstration" } else { "Completed handwritten strokes" }}
                aria-valuemin="0" aria-valuemax={total.to_string()}
                aria-valuenow={if props.replaying { None } else { Some(completed.to_string()) }}
                aria-valuetext={if props.replaying { "Demonstration in progress".to_owned() } else { format!("{completed} of {total} strokes completed, {} mistakes", props.mistakes) }}>
                {for props.segments.iter().enumerate().map(|(index, segment)| {
                    let status = match segment.state {
                        StrokeState::Pending => "pending", StrokeState::Active => "active", StrokeState::Clean => "clean", StrokeState::Mistake => "mistake", StrokeState::Assisted => "assisted",
                    };
                    let label = if props.replaying { format!("Demonstration stroke {} of {total}", index + 1) } else { format!("Stroke {}: {status}, {} mistakes{}", index + 1, segment.mistakes, if segment.assisted { ", with assistance" } else { "" }) };
                    let style = format!("--hanzi-segment-delay:{}ms;--hanzi-segment-duration:{}ms", index.saturating_mul(props.interval_ms), props.duration_ms);
                    html! {
                        <div key={index} class="hanzi-progress-segment relative min-w-0 flex-1 overflow-hidden rounded-full border border-line bg-raised"
                            data-stroke-state={if props.replaying { "replay" } else { status }}
                            data-stroke-severity={if segment.mistakes > 1 || segment.assisted { "repeated" } else { "single" }}
                            title={label.clone()} aria-label={label} {style}>
                            if props.replaying { <div class="hanzi-stroke-replay-fill absolute inset-0 bg-accent" /> }
                        </div>
                    }
                })}
            </div>
            if !props.replaying && total > 0 && completed == total {
                <p role="status" class="text-center text-xs text-muted">{"Character completed"}</p>
            }
        </div>
    }
}
