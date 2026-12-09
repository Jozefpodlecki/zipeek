use gloo::timers::callback::Timeout;
use yew::prelude::*;

use crate::platform::performance_clock::use_performance_clock;

use zipeek_application::notifications::{Action, NotificationId, NotificationLifetime, Phase};

#[hook]
pub fn use_notification_timer(
    id: NotificationId,
    phase: Phase,
    lifetime: NotificationLifetime,
    paused: bool,
    dispatch: Callback<Action>,
) {
    let clock = use_performance_clock();
    let remaining = use_mut_ref(move || match lifetime {
        NotificationLifetime::Timed(ms) => Some(ms),
        NotificationLifetime::Persistent => None,
    });
    use_effect_with((phase, paused), move |(phase, paused)| {
        let phase = *phase;
        let started = clock.now_ms();
        let duration = match phase {
            Phase::Entering => Some(32),
            Phase::Exiting => Some(150),
            Phase::Visible if !paused => *remaining.borrow(),
            Phase::Visible => None,
        };
        let timer = duration.map(|duration| {
            Timeout::new(duration, move || {
                let action = match phase {
                    Phase::Entering => Action::Show(id),
                    Phase::Visible => Action::Dismiss(id),
                    Phase::Exiting => Action::Remove(id),
                };
                dispatch.emit(action);
            })
        });
        move || {
            if phase == Phase::Visible && duration.is_some() {
                let elapsed = (clock.now_ms() - started).max(0.0) as u32;
                let mut remaining = remaining.borrow_mut();
                *remaining = (*remaining).map(|ms| ms.saturating_sub(elapsed));
            }
            drop(timer);
        }
    });
}
