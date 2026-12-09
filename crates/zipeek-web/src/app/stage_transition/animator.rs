use zipeek_browser::motion::prefers_reduced_motion;
use std::{
    cell::Cell,
    rc::Rc,
};

use zipeek_browser::animation::FrameQueue;
use web_sys::{HtmlElement, Window};
use yew::NodeRef;

use super::progress::{AnimationProgress, StageStyle};
use zipeek_browser::time::PerformanceClock;

pub use super::progress::StageAnimation;

pub struct StageAnimator {
    clock: PerformanceClock,
    region: NodeRef,
    window: Window,
}

impl StageAnimator {
    pub fn new(clock: PerformanceClock, region: NodeRef, window: Window) -> Self {
        Self {
            clock,
            region,
            window,
        }
    }

    pub fn prefers_reduced_motion(&self) -> bool {
        prefers_reduced_motion(&self.window)
    }

    pub fn play(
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
        AnimationHandle {
            run,
            style: Some(style),
        }
    }
}

struct AnimationRun {
    active: Rc<Cell<bool>>,
    frames: FrameQueue,
    progress: Option<AnimationProgress>,
}

impl AnimationRun {
    fn new(progress: AnimationProgress) -> Self {
        Self {
            active: Rc::new(Cell::new(true)),
            frames: FrameQueue::default(),
            progress: Some(progress),
        }
    }

    fn empty() -> Self {
        Self {
            active: Rc::new(Cell::new(false)),
            frames: FrameQueue::default(),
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
        frames: &FrameQueue,
        active: &Rc<Cell<bool>>,
        progress: &AnimationProgress,
    ) {
        let active = Rc::clone(active);
        let progress = progress.clone();
        frames.schedule(move |_, frames| {
            if !active.get() {
                return;
            }
            let complete = progress.advance();
            if !complete && active.get() {
                Self::queue_frame(frames, &active, &progress);
            }
        });
    }

    fn cancel(&self) {
        self.active.set(false);
        self.frames.cancel();
    }
}

pub struct AnimationHandle {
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
