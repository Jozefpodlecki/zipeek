use super::LinearProgress;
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
}

#[function_component(StrokeProgress)]
pub fn stroke_progress(props: &StrokeProgressProps) -> Html {
    let total = props.segments.len();
    let completed = props.completed;
    html! {
        <div
            class="mx-auto w-full max-w-[560px] mt-2"
            data-hanzi-training-progress=""
        >
            <LinearProgress
                class="flex h-2.5 gap-1.5"
                label="Completed handwritten strokes"
                maximum={total.to_string()}
                value={completed.to_string()}
                value_text={format!("{completed} of {total} strokes completed, {} mistakes", props.mistakes)}
            >
                {for props.segments.iter().enumerate().map(|(index, segment)| {
                    let status = match segment.state {
                        StrokeState::Pending => "pending",
                        StrokeState::Active => "active",
                        StrokeState::Clean => "clean",
                        StrokeState::Mistake => "mistake",
                        StrokeState::Assisted => "assisted",
                    };
                    let label = format!("Stroke {}: {status}, {} mistakes{}", index + 1, segment.mistakes, if segment.assisted { ", with assistance" } else { "" });
                    let appearance = match segment.state {
                        StrokeState::Pending => "border-line bg-raised",
                        StrokeState::Active => "border-accent bg-accent-soft",
                        StrokeState::Clean => "border-accent bg-accent",
                        StrokeState::Mistake if segment.mistakes <= 1 && !segment.assisted => "border-accent bg-[color-mix(in_srgb,var(--accent)_48%,var(--surface))]",
                        StrokeState::Mistake | StrokeState::Assisted => "border-dashed border-accent bg-accent-soft",
                    };
                    html! {
                        <div
                            key={index}
                            class={classes!("relative", "min-w-0", "flex-1", "overflow-hidden", "rounded-full", "border", "transition-colors", "duration-[160ms]", "ease-in-out", "motion-reduce:transition-none", appearance)}
                            data-stroke-state={status}
                            data-stroke-severity={if segment.mistakes > 1 || segment.assisted { "repeated" } else { "single" }}
                            title={label.clone()}
                            aria-label={label}
                        />
                    }
                })}
            </LinearProgress>
        </div>
    }
}
