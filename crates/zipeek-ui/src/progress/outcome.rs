use yew::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SegmentState {
    Pending,
    Matched,
    Assisted,
    Failed,
}

impl SegmentState {
    const fn presentation(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Self::Pending => ("Pending", "bg-raised text-muted", ""),
            Self::Matched => ("Matched", "bg-brand-action text-white", "✓"),
            Self::Assisted => ("Assisted", "bg-accent-soft text-ink", "~"),
            Self::Failed => ("Failed", "bg-raised text-danger border-danger", "×"),
        }
    }
}

#[derive(Properties, PartialEq)]
pub struct OutcomeProgressProps {
    pub segments: Vec<SegmentState>,
    pub label: AttrValue,
    pub item_label: AttrValue,
}

#[function_component(OutcomeProgress)]
pub fn outcome_progress(props: &OutcomeProgressProps) -> Html {
    html! {
        <div
            class="flex gap-1"
            role="group"
            aria-label={props.label.clone()}
        >
            {for props.segments.iter().enumerate().map(|(slot, segment)| {
                let (label, color, mark) = segment.presentation();
                let class = format!("flex h-4 min-w-0 flex-1 items-center justify-center rounded-sm border border-line text-xs {color}");
                html! {
                    <span
                        {class}
                        title={label}
                        aria-label={format!("{} {}: {label}", props.item_label, slot + 1)}
                        data-outcome={label}
                    >
                        {mark}
                    </span>
                }
            })}
        </div>
    }
}
