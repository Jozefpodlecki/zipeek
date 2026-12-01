use std::{cell::RefCell, rc::Rc};

use animato::{Easing, Tween, Update};
use web_sys::CssStyleDeclaration;

use crate::services::performance_clock::PerformanceClock;

#[derive(Clone, Copy)]
pub(crate) enum StageAnimation {
    Entrance,
    Exchange,
    Exit,
}

impl StageAnimation {
    fn initial(self) -> (f32, f32) {
        match self {
            Self::Entrance => (0.0, 8.0),
            Self::Exchange | Self::Exit => (1.0, 0.0),
        }
    }

    fn position(self, value: f32) -> (f32, f32) {
        match self {
            Self::Entrance => (value, 8.0 * (1.0 - value)),
            Self::Exit => (1.0 - value, -8.0 * value),
            Self::Exchange if value < 0.5 => {
                (1.0 - value * 2.0, -8.0 * value * 2.0)
            }
            Self::Exchange => ((value - 0.5) * 2.0, 8.0 * (1.0 - value)),
        }
    }
}

#[derive(Clone)]
pub(super) struct StageStyle(CssStyleDeclaration);

impl StageStyle {
    pub(super) fn new(style: CssStyleDeclaration) -> Self {
        Self(style)
    }

    pub(super) fn apply(&self, opacity: f32, offset: f32) {
        let _ = self.0.set_property("--zipeek-stage-opacity", &format!("{opacity:.3}"));
        let _ = self.0.set_property("--zipeek-stage-offset", &format!("{offset:.2}px"));
    }

    pub(super) fn clear(&self) {
        let _ = self.0.remove_property("--zipeek-stage-opacity");
        let _ = self.0.remove_property("--zipeek-stage-offset");
    }
}

#[derive(Clone)]
pub(super) struct AnimationProgress(Rc<RefCell<AnimationProgressInner>>);

struct AnimationProgressInner {
    tween: Tween<f32>,
    clock: PerformanceClock,
    previous_ms: f64,
    animation: StageAnimation,
    style: StageStyle,
    on_exchange: Option<Box<dyn FnOnce()>>,
    on_complete: Option<Box<dyn FnOnce()>>,
}

impl AnimationProgress {
    pub(super) fn new(
        clock: PerformanceClock,
        animation: StageAnimation,
        duration: f32,
        style: StageStyle,
        on_exchange: Option<Box<dyn FnOnce()>>,
        on_complete: Option<Box<dyn FnOnce()>>,
    ) -> Self {
        let (opacity, offset) = animation.initial();
        style.apply(opacity, offset);
        let previous_ms = clock.now_ms();
        Self(Rc::new(RefCell::new(AnimationProgressInner {
            tween: Tween::new(0.0_f32, 1.0)
                .duration(duration)
                .easing(Easing::EaseOutCubic)
                .build(),
            clock,
            previous_ms,
            animation,
            style,
            on_exchange,
            on_complete,
        })))
    }

    pub(super) fn advance(&self) -> bool {
        self.0.borrow_mut().advance()
    }
}

impl AnimationProgressInner {
    fn advance(&mut self) -> bool {
        let now = self.clock.now_ms();
        let seconds = ((now - self.previous_ms) / 1000.0).clamp(0.0, 0.1);
        self.previous_ms = now;
        self.tween.update(seconds as f32);
        let value = self.tween.value();
        let (opacity, offset) = self.animation.position(value);
        self.style.apply(opacity, offset);

        if matches!(self.animation, StageAnimation::Exchange) && value >= 0.5 {
            if let Some(exchange) = self.on_exchange.take() {
                exchange();
            }
        }
        if self.tween.is_complete() {
            if let Some(exchange) = self.on_exchange.take() {
                exchange();
            }
            self.style.clear();
            if let Some(complete) = self.on_complete.take() {
                complete();
            }
            return true;
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::StageAnimation;

    #[test]
    fn initial_and_terminal_positions() {
        assert_eq!(StageAnimation::Entrance.initial(), (0.0, 8.0));
        assert_eq!(StageAnimation::Exchange.initial(), (1.0, 0.0));
        assert_eq!(StageAnimation::Exit.initial(), (1.0, 0.0));
        assert_eq!(StageAnimation::Entrance.position(1.0), (1.0, 0.0));
        assert_eq!(StageAnimation::Exit.position(1.0), (0.0, -8.0));
        assert_eq!(StageAnimation::Exchange.position(0.5), (0.0, 4.0));
        assert_eq!(StageAnimation::Exchange.position(1.0), (1.0, 0.0));
    }
}
