use zipeek_ui::typography::Typography;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::input::Checkbox;
use crate::settings::use_preferences_service;
use crate::shared::notifications::use_notification_bus;
use crate::word_sets::use_word_set_repository;
use wasm_bindgen_futures::spawn_local;
use web_sys::HtmlInputElement;
use yew::prelude::*;

#[function_component(RecordingControl)]
pub fn recording_control() -> Html {
    let cap_notifications = use_notification_bus();
    let cap_preferences = use_preferences_service();
    let cap_word_sets = use_word_set_repository();
    let recording = use_state(|| cap_preferences.recording_enabled());
    let busy = use_state_eq(|| false);
    let in_flight = use_mut_ref(|| false);
    let feedback = use_state(|| None::<String>);
    {
        let notifications = cap_notifications.recording.clone();
        let preferences = cap_preferences.clone();
        let recording = recording.clone();
        use_effect_with((), move |_| {
            let subscription = notifications.subscribe(move || {
                recording.set(preferences.recording_enabled());
            });
            move || drop(subscription)
        });
    }
    let on_change = {
        let repository = cap_word_sets.clone();
        let preferences = cap_preferences.clone();
        let recording = recording.clone();
        let feedback = feedback.clone();
        let busy = busy.clone();
        let in_flight = in_flight.clone();
        Callback::from(move |event: Event| {
            if *in_flight.borrow() {
                return;
            }
            let enabled = event.target_unchecked_into::<HtmlInputElement>().checked();
            *in_flight.borrow_mut() = true;
            busy.set(true);
            feedback.set(None);
            let repository = repository.clone();
            let preferences = preferences.clone();
            let recording = recording.clone();
            let feedback = feedback.clone();
            let busy = busy.clone();
            let in_flight = in_flight.clone();
            spawn_local(async move {
                let result = repository.set_learning(enabled).await;
                recording.set(preferences.recording_enabled());
                feedback.set(result.err());
                *in_flight.borrow_mut() = false;
                busy.set(false);
            });
        })
    };
    let enabled = matches!(&*recording, Ok(true));
    html! {
        <section class="space-y-3" data-learning-recording-summary="">
            <label class="flex cursor-theme-pointer items-center justify-between gap-3 rounded-lg border border-line bg-raised px-3 py-2.5">
                <span class="min-w-0">
                    <span class="block text-sm font-semibold">{"Enable learning"}</span>
                    <span class="block text-xs text-muted">{"Record Practice and game outcomes and show the learning animal."}</span>
                </span>
                <Checkbox
                    label="Enable learning"
                    checked={enabled}
                    disabled={*busy}
                    on_change={on_change}
                    class="relative h-6 w-10 shrink-0 cursor-theme-pointer appearance-none rounded-full border border-line bg-surface after:absolute after:top-0.5 after:left-0.5 after:size-4 after:rounded-full after:bg-muted after:transition-transform checked:border-accent checked:bg-accent-soft checked:after:translate-x-4 checked:after:bg-accent focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent motion-reduce:after:transition-none"
                    data={DataAttributes::default().with("data-personal-learning-history-toggle", "")}
                    as_switch={true}
                />
            </label>
            <p class={Typography::Caption.class()} data-learning-recording-status="">
                {if enabled { "Learning is enabled. Saved data stays on this device." } else { "Learning is disabled. Enable it at any time; your saved data is retained." }}
            </p>
            if *busy { <p role="status" class={Typography::Caption.class()}>{"Moving Word Sets and updating learning settings..."}</p> }
            if let Some(error) = feedback.as_ref() {
                <p role="alert" class="break-words text-sm text-ink">{error.clone()}</p>
            }
            if let Err(error) = &*recording {
                <p role="alert" class="break-words text-sm text-ink">{error.clone()}</p>
            }
        </section>
    }
}
