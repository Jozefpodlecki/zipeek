use yew::{AttrValue, Html, Properties, classes, function_component, html};
use yew_icons::{Icon, IconData};

pub const PRIMARY_STATES: [&str; 7] = [
    "pending", "running", "completed", "deferred", "blocked", "failed", "retry_scheduled",
];

pub fn state_label(state: &str) -> &str {
    match state {
        "pending" => "Pending",
        "running" => "Running",
        "completed" => "Completed",
        "deferred" => "Deferred",
        "blocked" => "Blocked",
        "failed" => "Failed",
        "retry_scheduled" => "Retry scheduled",
        "cancelled" => "Cancelled",
        "interrupted" => "Interrupted",
        "stale" => "Stale",
        "unchanged" => "Unchanged",
        other => other,
    }
}

pub fn state_icon(state: &str) -> (IconData, &'static str) {
    match state {
        "pending" => (IconData::LUCIDE_CIRCLE, "text-muted"),
        "running" => (IconData::LUCIDE_ACTIVITY, "text-accent"),
        "completed" | "unchanged" => (IconData::LUCIDE_CHECK_CIRCLE, "text-success"),
        "deferred" => (IconData::LUCIDE_CLOCK, "text-muted"),
        "blocked" => (IconData::LUCIDE_LOCK, "text-warning"),
        "failed" => (IconData::LUCIDE_ALERT_TRIANGLE, "text-danger"),
        "retry_scheduled" => (IconData::LUCIDE_REFRESH_CW, "text-warning"),
        "cancelled" | "interrupted" => (IconData::LUCIDE_SQUARE, "text-muted"),
        _ => (IconData::LUCIDE_INFO, "text-muted"),
    }
}

#[derive(Properties, PartialEq)]
pub struct JobStateProps {
    pub state: AttrValue,
    #[prop_or_default]
    pub with_label: bool,
}

#[function_component(JobStateIndicator)]
pub fn job_state_indicator(props: &JobStateProps) -> Html {
    let label = state_label(&props.state);
    let (icon, tone) = state_icon(&props.state);
    html! {
        <span
            class="inline-flex items-center gap-1.5"
            data-refinement-job-state={props.state.clone()}
            role="img"
            aria-label={label.to_owned()}
            title={if props.state.as_str() == "blocked" { "Blocked: awaiting source reconciliation or entry creation" } else { label }.to_owned()}
        >
            <Icon
                data={icon}
                width="17px"
                height="17px"
                class={classes!("shrink-0", tone)}
            />
            if props.with_label {
                <span class="text-xs text-muted">{label.to_owned()}</span>
            }
        </span>
    }
}
