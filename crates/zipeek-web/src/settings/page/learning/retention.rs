use std::{cell::Cell, rc::Rc};
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_icons::IconData;
use zipeek_application::preferences::{HistoryRetention, HistoryRetentionAge};
use zipeek_ui::{
    button::Button,
    config::*,
    input::{ConfigRangeField, SwitchControl},
};

use crate::{
    platform::service_hooks::use_runtime_kind,
    settings::{use_preferences, use_preferences_service},
};
use zipeek_services::RuntimeKind;

#[derive(Clone, Copy)]
enum RetentionChange {
    Enabled(bool),
    Age(HistoryRetentionAge),
    Interval(u16),
    Batch(u16),
}

impl RetentionChange {
    fn apply(self, policy: &mut HistoryRetention) {
        match self {
            Self::Enabled(value) => policy.enabled = value,
            Self::Age(value) => policy.minimum_age = value,
            Self::Interval(value) => policy.interval_minutes = value,
            Self::Batch(value) => policy.batch_size = value,
        }
    }
}

#[function_component(HistoryRetentionSettings)]
pub fn history_retention_settings() -> Html {
    let runtime = use_runtime_kind();
    let preferences = use_preferences_service();
    let policy = use_preferences().history_retention;
    let error = use_state(|| None::<String>);
    let busy = use_state_eq(|| false);
    let in_flight = use_mut_ref(|| false);
    let alive = use_mut_ref(|| Rc::new(Cell::new(true)));
    {
        let alive = alive.borrow().clone();
        use_effect_with((), move |_| move || alive.set(false));
    }
    let save = {
        let error = error.clone();
        let busy = busy.clone();
        let alive = alive.borrow().clone();
        Callback::from(move |change: RetentionChange| {
            if *in_flight.borrow() {
                return;
            }
            *in_flight.borrow_mut() = true;
            busy.set(true);
            let preferences = preferences.clone();
            let error = error.clone();
            let busy = busy.clone();
            let in_flight = in_flight.clone();
            let alive = alive.clone();
            spawn_local(async move {
                let result = preferences
                    .update(move |settings| change.apply(&mut settings.history_retention))
                    .await;
                *in_flight.borrow_mut() = false;
                if alive.get() {
                    error.set(result.err());
                    busy.set(false);
                }
            });
        })
    };
    if runtime == RuntimeKind::Android {
        return html! { <p class="text-sm text-muted">{"Automatic history cleanup is currently available in desktop and browser Zipeek."}</p> };
    }
    let toggle = save.reform(RetentionChange::Enabled);
    html! {
        <section class="space-y-4" data-history-retention-settings="">
            <ConfigSection label="Automatic history cleanup" description="Permanently delete the oldest saved Practice and game events. Deleted evidence stops contributing to history, saved mistakes and derived progress. Word Sets and simulator evidence are retained.">
                <SwitchControl label="Automatic history cleanup" checked={policy.enabled} disabled={*busy} on_change={toggle} />
            </ConfigSection>
            <ConfigSection label="Delete events older than" description="Only events older than this cutoff are eligible; the oldest are removed first.">
                <ConfigOptionGroup layout={ConfigLayout::Segments}>
                    {for HistoryRetentionAge::ALL.into_iter().map(|(value, label)| {
                        let save = save.clone();
                        html! { <Button pressed={(policy.minimum_age == value).to_string()} disabled={*busy}
                            class={classes!(CONFIG_CHOICE_CLASS, CONFIG_COMPACT_CLASS)}
                            on_click={Callback::from(move |_: MouseEvent| save.emit(RetentionChange::Age(value)))}><>{label}</></Button> }
                    })}
                </ConfigOptionGroup>
            </ConfigSection>
            <ConfigRangeField slider_id="history-cleanup-interval" label="Cleanup interval (minutes)" icon={IconData::LUCIDE_CLOCK}
                value={usize::from(policy.interval_minutes)} min={1} max={1440} step={1} disabled={*busy}
                on_change={save.reform(|value: usize| RetentionChange::Interval(value as u16))} compact={true} />
            <ConfigRangeField slider_id="history-cleanup-batch" label="Events per cleanup" icon={IconData::LUCIDE_FILTER}
                value={usize::from(policy.batch_size)} min={1} max={100} step={1} disabled={*busy}
                on_change={save.reform(|value: usize| RetentionChange::Batch(value as u16))} compact={true} />
            <p class="text-xs text-muted">{"Cleanup runs while Zipeek is open and waits during Practice. Browser scheduling can be delayed while a tab is suspended."}</p>
            if let Some(message) = error.as_ref() { <p role="alert" class="text-sm text-ink">{message}</p> }
        </section>
    }
}
