use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use gloo::render::{request_animation_frame, AnimationFrame};
use web_sys::{HtmlElement, Window};
use yew::NodeRef;

use super::progress::{AnimationProgress, StageStyle};
use crate::services::performance_clock::PerformanceClock;

pub(crate) use super::progress::StageAnimation;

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

        let style = StageStyle::new(element.style());
        let progress = AnimationProgress::new(
            self.clock.clone(),
            animation,
            duration,
            style.clone(),
            on_exchange,
            on_complete,
        );
        let run = AnimationRun::new(progress);
        run.request_next_frame();
        AnimationHandle { run, style: Some(style) }
    }
}

struct AnimationRun {
    active: Rc<Cell<bool>>,
    frames: Rc<RefCell<Option<AnimationFrame>>>,
    progress: Option<AnimationProgress>,
}

impl AnimationRun {
    fn new(progress: AnimationProgress) -> Self {
        Self {
            active: Rc::new(Cell::new(true)),
            frames: Rc::new(RefCell::new(None)),
            progress: Some(progress),
        }
    }

    fn empty() -> Self {
        Self {
            active: Rc::new(Cell::new(false)),
            frames: Rc::new(RefCell::new(None)),
            progress: None,
        }
    }

    fn request_next_frame(&self) {
        let Some(progress) = &self.progress else {
            return;
        };
        Self::queue_frame(&self.frames, &self.active, progress);
    }

    fn queue_frame(
        frames: &Rc<RefCell<Option<AnimationFrame>>>,
        active: &Rc<Cell<bool>>,
        progress: &AnimationProgress,
    ) {
        let weak_frames = Rc::downgrade(frames);
        let active = Rc::clone(active);
        let progress = progress.clone();
        let frame = request_animation_frame(move |_| {
            if !active.get() {
                return;
            }
            let Some(frames) = weak_frames.upgrade() else {
                return;
            };
            frames.borrow_mut().take();
            let complete = progress.advance();
            if !complete && active.get() {
                Self::queue_frame(&frames, &active, &progress);
            }
        });
        *frames.borrow_mut() = Some(frame);
    }

    fn cancel(&self) {
        self.active.set(false);
        self.frames.borrow_mut().take();
    }
}

pub(crate) struct AnimationHandle {
    run: AnimationRun,
    style: Option<StageStyle>,
}

impl AnimationHandle {
    fn empty() -> Self {
        Self {
            run: AnimationRun::empty(),
            style: None,
        }
    }
}

impl Drop for AnimationHandle {
    fn drop(&mut self) {
        self.run.cancel();
        if let Some(style) = &self.style {
            style.clear();
        }
    }
}
