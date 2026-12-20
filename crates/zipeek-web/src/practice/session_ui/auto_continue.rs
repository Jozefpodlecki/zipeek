use gloo::timers::callback::Timeout;
use yew::prelude::*;

/// Session-owned suspension while leaving or transitioning between exercises.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct ContinuationAllowed(pub bool);

/// The caller supplies an eligible completed round and its existing submission action.
#[hook]
pub(super) fn use_auto_continue(eligible: bool, submit: Callback<()>) {
    let preferences = crate::settings::use_preferences_service().read();
    let allowed = use_context::<ContinuationAllowed>().is_some_and(|value| value.0);
    let delay = u32::from(preferences.auto_continue_delay_seconds.min(2)) * 1000;
    let enabled = eligible && allowed && preferences.auto_continue_exercises;
    // Keep the latest callback without restarting the timer on unrelated renders.
    let latest = use_mut_ref(|| submit.clone());
    *latest.borrow_mut() = submit;
    use_effect_with((enabled, delay), move |(enabled, delay)| {
        let timer = enabled.then(|| Timeout::new(*delay, move || {
            let callback = latest.borrow().clone();
            callback.emit(());
        }));
        move || drop(timer)
    });
}
