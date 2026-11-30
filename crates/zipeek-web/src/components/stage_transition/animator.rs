use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use animato::{Easing, Tween, Update};
use gloo::render::{AnimationFrame, request_animation_frame};
use web_sys::{HtmlElement, Window};
use yew::NodeRef;

use crate::services::performance_clock::PerformanceClock;

#[derive(Clone, Copy)]
pub(crate) enum StageAnimation {
    Entrance,
    Exchange,
    Exit,
}

pub(crate) struct StageAnimator {
    clock: PerformanceClock,
    region: NodeRef,
    window: Window,
}

impl StageAnimator {
    pub(crate) fn new(clock: PerformanceClock, region: NodeRef, window: Window) -> Self {
        Self {
            clock,
            region,
            window,
        }
    }

    pub(crate) fn prefers_reduced_motion(&self) -> bool {
        self.window
            .match_media("(prefers-reduced-motion: reduce)")
            .ok()
            .flatten()
            .is_some_and(|media| media.matches())
    }

    pub(crate) fn play(
        &self,
        animation: StageAnimation,
        duration: f32,
        on_exchange: Option<Box<dyn FnOnce()>>,
        on_complete: Option<Box<dyn FnOnce()>>,
    ) -> AnimationHandle {
        if self.prefers_reduced_motion() {
            if let Some(exchange) = on_exchange {
                exchange();
            }
            if let Some(complete) = on_complete {
                complete();
            }
            return AnimationHandle::empty();
        }

        let Some(element) = self.region.cast::<HtmlElement>() else {
            if let Some(exchange) = on_exchange {
                exchange();
            }
            if let Some(complete) = on_complete {
                complete();
            }
            return AnimationHandle::empty();
        };

        let style = element.style();
        let (initial_opacity, initial_offset) = match animation {
            StageAnimation::Entrance => ("0", "8px"),
            StageAnimation::Exchange | StageAnimation::Exit => ("1", "0px"),
        };
        let _ = style.set_property("--zipeek-stage-opacity", initial_opacity);
        let _ = style.set_property("--zipeek-stage-offset", initial_offset);

        let frames = Rc::new(RefCell::new(None));
        let active = Rc::new(Cell::new(true));
        let progress = AnimationProgress {
            tween: Tween::new(0.0_f32, 1.0)
                .duration(duration)
                .easing(Easing::EaseOutCubic)
                .build(),
            clock: self.clock.clone(),
            previous_ms: self.clock.now_ms(),
            animation,
            element: element.clone(),
            on_exchange,
            on_complete,
        };
        let progress = Rc::new(RefCell::new(progress));
        queue_frame(&frames, &active, &progress);

        AnimationHandle {
            active,
            frames,
            element: Some(element),
        }
    }
}

struct AnimationProgress {
    tween: animato::Tween<f32>,
    clock: PerformanceClock,
    previous_ms: f64,
    animation: StageAnimation,
    element: HtmlElement,
    on_exchange: Option<Box<dyn FnOnce()>>,
    on_complete: Option<Box<dyn FnOnce()>>,
}

impl AnimationProgress {
    fn advance(&mut self) -> bool {
        let now = self.clock.now_ms();
        let seconds = ((now - self.previous_ms) / 1000.0).clamp(0.0, 0.1);
        self.previous_ms = now;
        self.tween.update(seconds as f32);
        let value = self.tween.value();

        let (opacity, offset) = match self.animation {
            StageAnimation::Entrance => (value, 8.0 * (1.0 - value)),
            StageAnimation::Exit => (1.0 - value, -8.0 * value),
            StageAnimation::Exchange if value < 0.5 => {
                (1.0 - value * 2.0, -8.0 * value * 2.0)
            }
            StageAnimation::Exchange => ((value - 0.5) * 2.0, 8.0 * (1.0 - value)),
        };

        let style = self.element.style();
        let _ = style.set_property("--zipeek-stage-opacity", &format!("{opacity:.3}"));
        let _ = style.set_property("--zipeek-stage-offset", &format!("{offset:.2}px"));

        if matches!(self.animation, StageAnimation::Exchange) && value >= 0.5 {
            if let Some(exchange) = self.on_exchange.take() {
                exchange();
            }
        }
        if self.tween.is_complete() {
            if let Some(exchange) = self.on_exchange.take() {
                exchange();
            }
            clear_style(&self.element);
            if let Some(complete) = self.on_complete.take() {
                complete();
            }
            return true;
        }
        false
    }
}

fn queue_frame(
    frames: &Rc<RefCell<Option<AnimationFrame>>>,
    active: &Rc<Cell<bool>>,
    progress: &Rc<RefCell<AnimationProgress>>,
) {
    let weak_frames = Rc::downgrade(frames);
    let active = active.clone();
    let progress = progress.clone();
    let frame = request_animation_frame(move |_| {
        if !active.get() {
            return;
        }
        let Some(frames) = weak_frames.upgrade() else {
            return;
        };
        frames.borrow_mut().take();
        let complete = progress.borrow_mut().advance();
        if !complete && active.get() {
            queue_frame(&frames, &active, &progress);
        }
    });
    *frames.borrow_mut() = Some(frame);
}

fn clear_style(element: &HtmlElement) {
    let style = element.style();
    let _ = style.remove_property("--zipeek-stage-opacity");
    let _ = style.remove_property("--zipeek-stage-offset");
}

pub(crate) struct AnimationHandle {
    active: Rc<Cell<bool>>,
    frames: Rc<RefCell<Option<AnimationFrame>>>,
    element: Option<HtmlElement>,
}

impl AnimationHandle {
    fn empty() -> Self {
        Self {
            active: Rc::new(Cell::new(false)),
            frames: Rc::new(RefCell::new(None)),
            element: None,
        }
    }
}

impl Drop for AnimationHandle {
    fn drop(&mut self) {
        self.active.set(false);
        self.frames.borrow_mut().take();
        if let Some(element) = &self.element {
            clear_style(element);
        }
    }
}
