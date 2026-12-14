use crate::app::{StageAnimation, StageAnimator};
use crate::platform::browser::use_browser_window;
use crate::platform::performance_clock::use_performance_clock;
use yew::prelude::*;
use zipeek_ui::overlay::OverlayState;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum OverlayDecision {
    Dismiss,
    Confirm,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Open,
    Closing(OverlayDecision),
    Delivered,
}

pub struct OverlayTransition {
    pub motion: NodeRef,
    pub state: OverlayState,
    pub request: Callback<OverlayDecision>,
}

/// One admitted exit, one animation, one delivery. The caller owns pending
/// operations and mounting; the shared transition owns local interaction.
#[hook]
pub fn use_overlay_transition(busy: bool, on_decision: Callback<OverlayDecision>) -> OverlayTransition {
    let window = use_browser_window();
    let clock = use_performance_clock();
    let motion = use_node_ref();
    let phase = use_state_eq(|| Phase::Open);
    let admitted = use_mut_ref(|| false);
    {
        let motion = motion.clone();
        let phase_handle = phase.clone();
        use_effect_with(*phase, move |phase| {
            let animator = StageAnimator::new(clock, motion, window);
            let animation = match *phase {
                Phase::Open => Some(animator.play(StageAnimation::Entrance, 0.18, None, None)),
                Phase::Closing(decision) => Some(animator.play(StageAnimation::Exit, 0.14, None, Some(Box::new(move || {
                    phase_handle.set(Phase::Delivered);
                    on_decision.emit(decision);
                })))),
                Phase::Delivered => None,
            };
            move || drop(animation)
        });
    }
    {
        let phase_handle = phase.clone();
        let admitted = admitted.clone();
        use_effect_with((*phase, busy), move |(phase, busy)| {
            // Normally delivery unmounts the surface. If the owner keeps it
            // mounted, a completed/rejected operation must not strand it in
            // the closing state; wait until its pending flag has cleared.
            if *phase == Phase::Delivered && !*busy {
                *admitted.borrow_mut() = false;
                phase_handle.set(Phase::Open);
            }
        });
    }
    let state = match *phase {
        Phase::Closing(_) => OverlayState::Closing,
        Phase::Delivered => OverlayState::Pending,
        Phase::Open if busy => OverlayState::Pending,
        Phase::Open => OverlayState::Open,
    };
    let request = Callback::from(move |decision: OverlayDecision| {
        if state.blocked() || *admitted.borrow() { return; }
        *admitted.borrow_mut() = true;
        phase.set(Phase::Closing(decision));
    });
    OverlayTransition { motion, state, request }
}
