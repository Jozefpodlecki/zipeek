use super::stroke_loading::StrokeStudy;
use crate::settings::HanziAnimationSpeed;
use yew::prelude::*;
use zipeek_ui::stroke_progress::{StrokeProgress as ProgressView, StrokeSegment, StrokeState};

#[derive(Properties, PartialEq)]
pub struct StrokeProgressProps {
    pub study: Option<Result<StrokeStudy, String>>,
    pub replay_epoch: Option<u64>,
    pub speed: HanziAnimationSpeed,
}

#[function_component(StrokeProgress)]
pub fn stroke_progress(props: &StrokeProgressProps) -> Html {
    let Some(Ok(study)) = &props.study else {
        return Html::default();
    };
    let session = &study.session;
    let completed = session.completed();
    let segments = (0..session.total())
        .map(|index| {
            let mistakes = session
                .mistakes_per_stroke()
                .get(index)
                .copied()
                .unwrap_or(0) as usize;
            let assisted = index < completed && session.progress_scores()[index].is_none();
            let state = if index < completed {
                if mistakes > 0 {
                    StrokeState::Mistake
                } else if assisted {
                    StrokeState::Assisted
                } else {
                    StrokeState::Clean
                }
            } else if index == completed {
                StrokeState::Active
            } else {
                StrokeState::Pending
            };
            StrokeSegment {
                state,
                mistakes,
                assisted,
            }
        })
        .collect::<Vec<_>>();
    html! { <ProgressView {segments} {completed} mistakes={session.mistakes() as usize} replaying={props.replay_epoch.is_some()} interval_ms={props.speed.stroke_interval_ms() as usize} duration_ms={props.speed.reveal_duration_ms() as usize} /> }
}
