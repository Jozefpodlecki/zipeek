use super::bytes;
use gloo::timers::callback::Interval;
use js_sys::Date;
use yew::prelude::*;
use zipeek_ui::progress::LinearProgress;

#[derive(Properties, PartialEq)]
pub struct TransferProgressProps {
    pub received: u64,
    pub total: Option<u64>,
    pub label: String,
    #[prop_or_default]
    pub verifying: bool,
}

#[function_component(TransferProgress)]
pub fn transfer_progress(props: &TransferProgressProps) -> Html {
    let sample = use_mut_ref(|| (0_u64, 0.0_f64, 0.0_f64));
    let rate = use_state_eq(|| 0.0_f64);
    {
        let sample = sample.clone();
        let rate = rate.clone();
        use_effect_with(
            (props.received, props.verifying),
            move |(received, verifying)| {
                let now = Date::now();
                let mut previous = sample.borrow_mut();
                if !*verifying && previous.1 > 0.0 && now > previous.1 && *received >= previous.0 {
                    let measured = (*received - previous.0) as f64 / ((now - previous.1) / 1000.0);
                    let smoothed = if previous.2 > 0.0 {
                        previous.2 * 0.7 + measured * 0.3
                    } else {
                        measured
                    };
                    *previous = (*received, now, smoothed);
                    rate.set(smoothed);
                } else {
                    *previous = (*received, now, 0.0);
                    rate.set(0.0);
                }
                || ()
            },
        );
    }
    {
        let sample = sample.clone();
        let rate = rate.clone();
        use_effect_with((), move |_| {
            let interval = Interval::new(1000, move || {
                let last = sample.borrow().1;
                if last > 0.0 && Date::now() - last > 5000.0 {
                    rate.set(0.0);
                }
            });
            move || drop(interval)
        });
    }
    let total = props.total.filter(|total| *total > 0);
    let percentage = total.map(|total| props.received.min(total) as f64 / total as f64 * 100.0);
    let remaining = total
        .filter(|_| *rate > 0.0 && !props.verifying)
        .map(|total| (total.saturating_sub(props.received) as f64 / *rate).ceil() as u64);
    html! {
        <div class="space-y-2 text-xs text-muted">
            <LinearProgress
                label={props.label.clone()}
                maximum="100"
                value={percentage.map(|value| format!("{value:.1}"))}
                class="h-2 overflow-hidden rounded-full bg-accent-soft"
            >
                if let Some(value) = percentage {
                    <div
                        class="h-full rounded-full bg-accent transition-[width] duration-300 motion-reduce:transition-none"
                        style={format!("width:{value:.2}%")}
                    />
                } else {
                    <div class="h-full w-1/3 rounded-full bg-accent animate-pulse motion-reduce:animate-none" />
                }
            </LinearProgress>
            <div class="flex flex-wrap items-center justify-between gap-2 tabular-nums">
                <span>{if let Some(total) = total { format!("{} / {}", bytes(props.received), bytes(total)) } else { bytes(props.received) }}</span>
                if !props.verifying && *rate > 0.0 { <span>{format!("{:.1} MiB/s", *rate / 1048576.0)}</span> }
                if let Some(seconds) = remaining { <span>{format!("~{}m {:02}s left", seconds / 60, seconds % 60)}</span> }
                if let Some(value) = percentage { <span>{format!("{value:.1}%")}</span> }
            </div>
        </div>
    }
}
