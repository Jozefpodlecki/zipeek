use std::{cell::RefCell, rc::Rc};

use gloo::render::{AnimationFrame, request_animation_frame};

#[derive(Clone, Default)]
pub struct FrameQueue(Rc<RefCell<Option<AnimationFrame>>>);

impl FrameQueue {
    pub fn schedule(&self, callback: impl FnOnce(f64, &Self) + 'static) -> bool {
        let mut pending = self.0.borrow_mut();
        if pending.is_some() {
            return false;
        }
        let weak = Rc::downgrade(&self.0);
        *pending = Some(request_animation_frame(move |timestamp| {
            if let Some(slot) = weak.upgrade() {
                let completed = slot.borrow_mut().take();
                drop(completed);
                callback(timestamp, &Self(slot));
            }
        }));
        true
    }

    pub fn cancel(&self) {
        let pending = self.0.borrow_mut().take();
        drop(pending);
    }
}
