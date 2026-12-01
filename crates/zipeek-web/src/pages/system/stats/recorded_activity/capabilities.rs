use yew::prelude::*;
use yew_icons::{Icon, IconData};

use super::projection::ActivitySnapshot;

#[derive(Properties, PartialEq)]
pub(super) struct CapabilitiesProps {
    pub snapshot: ActivitySnapshot,
}

fn capability_title(id: &str) -> String {
    id.split('_')
        .map(|word| {
            let mut letters = word.chars();
            match letters.next() {
                Some(first) => format!("{}{}", first.to_uppercase(), letters.as_str()),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[function_component(Capabilities)]
pub(super) fn capabilities(props: &CapabilitiesProps) -> Html {
    let snapshot = &props.snapshot;
    let assessed_items = snapshot.items.iter().filter(|item| item.correct > 0).count();
    let candidate_days = snapshot.items.iter().filter(|item| item.threshold_days > 0).count();
    html! {
        <div class="space-y-4" data-stats-capability-evidence="">
            <div class="grid grid-cols-2 gap-3 lg:grid-cols-3">
                {for [
                    ("Observed skills", snapshot.capabilities.len()),
                    ("Items with a correct observation", assessed_items),
                    ("Items with a threshold day", candidate_days),
                ].into_iter().map(|(label, value)| html! {
                    <div key={label} class="rounded-xl border border-line bg-surface p-4">
                        <p class="text-xs text-muted">{label}</p>
                        <p class="mt-2 text-2xl font-semibold tabular-nums text-ink">{value}</p>
                    </div>
                })}
            </div>
            <div class="rounded-xl border border-line bg-surface p-4">
                <h3 class="flex items-center gap-2 font-semibold text-ink">
                    <Icon data={IconData::LUCIDE_BOOK_OPEN} width="18" height="18" />
                    {"Recorded capability evidence"}
                </h3>
                <p class="mt-1 text-sm text-muted">{"Item-level observations actually saved in personal Practice history."}</p>
                if snapshot.capabilities.is_empty() {
                    <p class="mt-4 text-sm text-muted">{"No item-level capability observations were saved."}</p>
                } else {
                    <div class="mt-4 divide-y divide-line">
                        {for snapshot.capabilities.iter().map(|capability| {
                            let rate = if capability.observations == 0 {
                                0
                            } else {
                                capability.correct * 100 / capability.observations
                            };
                            html! {
                                <div key={capability.id.clone()} class="py-3" data-stats-capability={capability.id.clone()}>
                                    <div class="flex flex-wrap justify-between gap-2">
                                        <span class="font-medium text-ink">{capability_title(&capability.id)}</span>
                                        <span class="text-sm tabular-nums text-muted">{format!("{} / {} correct", capability.correct, capability.observations)}</span>
                                    </div>
                                    <div class="mt-2 h-2 overflow-hidden rounded-full bg-raised">
                                        <div class="h-full rounded-full bg-accent/70" style={format!("width: {rate}%")} />
                                    </div>
                                    <p class="mt-2 text-xs text-muted">{format!("{} distinct items · {} UTC threshold days", capability.items, capability.threshold_days)}</p>
                                </div>
                            }
                        })}
                    </div>
                }
            </div>
            <section class="rounded-xl border border-line bg-raised/60 p-4" data-stats-evidence-limitations="">
                <p class="text-sm font-medium text-ink">{"What these numbers mean"}</p>
                <p class="mt-1 text-sm text-muted">{"A threshold day means at least ten unassisted correct item observations across three saved Practice sessions on one UTC date. This is a diagnostic evidence candidate, not a verified recognition day or mastery award. Learner-local dates, 24-hour spacing, other competency rules, and unsupported game evidence are not established by this report."}</p>
            </section>
        </div>
    }
}

#[function_component(EvidenceInsights)]
pub(super) fn evidence_insights(props: &CapabilitiesProps) -> Html {
    let mut items = props.snapshot.items.iter().filter(|item| item.observations > item.correct).collect::<Vec<_>>();
    items.sort_by(|a, b| {
        let a_errors = a.observations - a.correct;
        let b_errors = b.observations - b.correct;
        b_errors.cmp(&a_errors).then(b.observations.cmp(&a.observations))
    });
    let items_with_errors = items.len();
    let total_errors = props.snapshot.items.iter().map(|item| item.observations - item.correct).sum::<usize>();
    html! {
        <div class="space-y-4" data-stats-evidence-insights="">
            <div class="grid grid-cols-2 gap-3">
                <div class="rounded-xl border border-line bg-surface p-4">
                    <p class="text-xs text-muted">{"Items with incorrect evidence"}</p>
                    <p class="mt-2 text-2xl font-semibold tabular-nums text-ink">{items_with_errors}</p>
                </div>
                <div class="rounded-xl border border-line bg-surface p-4">
                    <p class="text-xs text-muted">{"Incorrect item observations"}</p>
                    <p class="mt-2 text-2xl font-semibold tabular-nums text-ink">{total_errors}</p>
                </div>
            </div>
            <section class="rounded-xl border border-line bg-surface p-4">
                <h3 class="font-semibold text-ink">{"Items to revisit"}</h3>
                <p class="mt-1 text-sm text-muted">{"Ranked by recorded incorrect item observations, not an inferred mastery score or due-date algorithm."}</p>
                if items.is_empty() {
                    <p class="mt-4 text-sm text-muted">{"No incorrect item observations in saved Practice history."}</p>
                } else {
                    <div class="mt-4 divide-y divide-line">
                        {for items.into_iter().take(40).map(|item| {
                            let errors = item.observations - item.correct;
                            html! {
                                <div key={format!("{}:{}", item.capability, item.target)} class="flex flex-wrap items-center justify-between gap-3 py-3" data-stats-review-target={item.target.clone()}>
                                    <div class="min-w-0">
                                        <p class="font-medium text-ink">{&item.target}</p>
                                        <p class="text-xs text-muted">{capability_title(&item.capability)}</p>
                                    </div>
                                    <div class="text-right text-xs tabular-nums text-muted">
                                        <p>{format!("{errors} incorrect of {}", item.observations)}</p>
                                        <p>{format!("{} observed days", item.observed_days)}</p>
                                    </div>
                                </div>
                            }
                        })}
                    </div>
                }
            </section>
        </div>
    }
}
