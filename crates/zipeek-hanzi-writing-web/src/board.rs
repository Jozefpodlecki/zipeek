use super::animation::*;
use super::replay::*;
use zipeek_application::practice::WritingGuidance;
use zipeek_application::preferences::HanziAnimationSpeed;
use zipeek_handwriting::WritingAnimation;
use zipeek_hanzi_writing::practice::StrokeStudy;

use super::direction_guide::*;
use web_sys::PointerEvent;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct WritingBoardProps {
    pub canvas: NodeRef,
    pub compact: bool,
    pub character: String,
    pub study: Option<Result<StrokeStudy, String>>,
    pub enabled: bool,
    pub guidance: WritingGuidance,
    pub drawing: bool,
    pub rejection_count: usize,
    pub animation: WritingAnimation,
    pub animation_speed: HanziAnimationSpeed,
    pub pointer_down: Callback<PointerEvent>,
    pub pointer_move: Callback<PointerEvent>,
    pub pointer_up: Callback<PointerEvent>,
    pub pointer_cancel: Callback<PointerEvent>,
}

#[derive(Properties, PartialEq)]
struct CanonicalStrokeOverlayProps {
    study: StrokeStudy,
    guidance: WritingGuidance,
    drawing: bool,
    rejection_count: usize,
    animation: WritingAnimation,
    animation_speed: HanziAnimationSpeed,
}

#[function_component(CanonicalStrokeOverlay)]
fn canonical_stroke_overlay(props: &CanonicalStrokeOverlayProps) -> Html {
    let completed = props.study.session.completed();
    let replay = props.animation.replay();
    let replaying = replay.is_some();
    let replay_start = replay.map_or(completed, |(_, start, _)| start);
    let assist = match &props.animation {
        WritingAnimation::Assisting { epoch, index } => Some((*epoch, *index)),
        _ => None,
    };
    let assisting = assist.is_some();
    let accepting = match &props.animation {
        WritingAnimation::Accepting { epoch, index, ink } => Some((*epoch, *index, ink)),
        _ => None,
    };
    html! {
        <svg
            class="pointer-events-none absolute inset-0 h-full w-full"
            viewBox="0 0 1024 1024"
            aria-hidden="true"
        >
            if let Some((epoch, _, fading)) = replay {
                <g
                    key={format!("replay-{epoch}")}
                    data-hanzi-replay=""
                    data-replay-fading={fading.to_string()}
                    data-replay-start={replay_start.to_string()}
                    class={if fading { "hanzi-demo-fade" } else { "" }}
                    style={format!("--hanzi-demo-fade-duration: {DEMO_FADE_MS}ms")}
                    transform="scale(1 -1) translate(0 -900)"
                >
                    <StrokeReplay
                        paths={props.study.paths.clone()}
                        strokes={props.study.session.reference_strokes().to_vec()}
                        namespace={format!("hanzi-replay-{epoch}")}
                        start={replay_start}
                        speed={props.animation_speed}
                    />
                </g>
            }
            if let Some((epoch, index)) = assist {
                if let (Some(outline), Some(path)) = (
                    props.study.paths.get(index),
                    props.study.session.reference_strokes().get(index).and_then(replay_median_path),
                ) {
                    <g
                        key={format!("assist-{epoch}")}
                        data-hanzi-assist=""
                        transform="scale(1 -1) translate(0 -900)"
                    >
                        <mask
                            id={format!("hanzi-assist-{epoch}")}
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
                                class="hanzi-replay-mask motion-reduce:[animation-duration:1ms]"
                            />
                        </mask>
                        <path
                            d={outline.clone()}
                            fill="var(--hanzi-board-complete)"
                            mask={format!("url(#hanzi-assist-{epoch})")}
                        />
                    </g>
                }
            }
            if let Some((epoch, index, ink)) = accepting {
                if let Some(raw) = median_path(ink) {
                    <path
                        key={format!("ink-{epoch}")}
                        d={raw}
                        fill="none"
                        stroke="var(--hanzi-board-ink)"
                        stroke-width="25.6"
                        stroke-linecap="round"
                        stroke-linejoin="round"
                        class="hanzi-accepted-ink"
                        style={format!("--hanzi-accept-duration: {ACCEPT_MS}ms")}
                    />
                }
                if let (Some(outline), Some(path)) = (props.study.paths.get(index), props.study.session.reference_strokes().get(index).and_then(replay_median_path)) {
                    <g
                        key={format!("accept-{epoch}")}
                        data-hanzi-accept=""
                        transform="scale(1 -1) translate(0 -900)"
                    >
                        <mask
                            id={format!("hanzi-accept-{epoch}")}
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
                                style={format!("--hanzi-replay-duration: {ACCEPT_MS}ms")}
                            />
                        </mask>
                        <path
                            d={outline.clone()}
                            fill="var(--hanzi-board-complete)"
                            mask={format!("url(#hanzi-accept-{epoch})")}
                        />
                    </g>
                }
            }
            <g transform="scale(1 -1) translate(0 -900)">
                {for props.study.paths.iter().enumerate().map(|(index, path)| {
                    let done = index < completed;
                    let expected = index == completed;
                    let fill = if done { "var(--hanzi-board-complete)" } else if expected { "var(--hanzi-board-cue)" } else { "var(--hanzi-board-ghost)" };
                    let opacity = if accepting.is_some_and(|(_, active, _)| active == index) || (replaying && index >= replay_start) {
                        "0"
                    } else if done && props.study.session.progress_scores()[index].is_none() {
                        "0.45"
                    } else if done {
                        "1"
                    } else if !assisting && props.guidance == WritingGuidance::FullGuide && expected {
                        "0.5"
                    } else if props.guidance == WritingGuidance::FullGuide {
                        "0.14"
                    } else {
                        "0"
                    };
                    html! { <path key={index} d={path.clone()} fill={fill} opacity={opacity}/> }
                })}
            </g>
            if props.guidance != WritingGuidance::None && !props.drawing && !replaying && !assisting && accepting.is_none() {
                if let Some(expected) = props.study.session.expected_stroke() {
                    <DirectionGuide
                        stroke={expected.clone()}
                        stroke_index={completed}
                        rejection_count={props.rejection_count}
                        guidance={props.guidance}
                    />
                }
            }
        </svg>
    }
}

#[function_component(WritingBoard)]
pub fn writing_board(props: &WritingBoardProps) -> Html {
    let assessment = if props.enabled {
        "ready"
    } else if props.study.is_none() {
        "loading"
    } else if matches!(&props.study, Some(Err(_))) {
        "unavailable"
    } else if !props.animation.is_idle() {
        "animating"
    } else {
        "complete"
    };

    let board_class = if props.compact {
        "relative mx-auto practice-writing-board-size"
    } else {
        "relative mx-auto standalone-writing-board-size"
    };
    html! {
        <div
            class={board_class}
            style={format!("--hanzi-replay-duration: {}ms; --hanzi-guide-duration: {}ms; --hanzi-pulse-duration: {}ms", props.animation_speed.reveal_duration_ms(), props.animation_speed.direction_duration_ms(), props.animation_speed.pulse_duration_ms())}
            data-hanzi-guidance={match props.guidance {
                WritingGuidance::None => "none",
                WritingGuidance::StartCue => "start",
                WritingGuidance::FullGuide => "full",
            }}
        >
            <canvas
                ref={props.canvas.clone()}
                width="640"
                height="640"
                aria-label={format!("Writing canvas for {}", props.character)}
                data-hanzi-canvas=""
                data-hanzi-character={props.character.clone()}
                data-hanzi-assessment={assessment}
                class="block aspect-square w-full rounded-xl border border-line bg-canvas cursor-theme-writing touch-none"
                onpointerdown={props.pointer_down.clone()}
                onpointermove={props.pointer_move.clone()}
                onpointerup={props.pointer_up.clone()}
                onpointercancel={props.pointer_cancel.clone()}
                onlostpointercapture={props.pointer_cancel.clone()}
            />
            if let Some(Ok(study)) = &props.study {
                <CanonicalStrokeOverlay
                    study={study.clone()}
                    guidance={props.guidance}
                    drawing={props.drawing}
                    rejection_count={props.rejection_count}
                    animation={props.animation.clone()}
                    animation_speed={props.animation_speed}
                />
            }
        </div>
    }
}
