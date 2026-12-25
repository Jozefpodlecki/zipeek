use yew::prelude::*;
use zipeek_db::refinement::*;
use zipeek_ui::display::*;
use zipeek_ui::layout::DisclosurePanel;

#[derive(Properties, PartialEq)]
pub struct Props {
    pub assessment: DifficultyAssessmentDetails,
}

#[function_component(DifficultyDetails)]
pub fn difficulty_details(props: &Props) -> Html {
    let assessment = &props.assessment;
    let score = assessment.score_hundredths.map_or_else(
        || "Unavailable".to_owned(),
        |value| format!("{}.{:02} / 10", value / 100, value % 100),
    );
    let mut items = vec![
        DescriptionItem::new("Methodology", format!("{} v{}", assessment.framework_id, assessment.version)),
        DescriptionItem::new("Review", if assessment.reviewed() { "Reviewed" } else { "Pending review" }),
        DescriptionItem::new("Input", if assessment.input_current { "Current" } else { "Stale or unbound" }),
        DescriptionItem::new("Assessed weight", format!("{}%", assessment.assessed_weight)),
        DescriptionItem::new("Overall score", score),
        DescriptionItem::new("Level", assessment.level.map_or_else(|| "Unavailable".into(), |value| value.to_string())),
    ];
    if let Some(provider) = &assessment.model_provider {
        items.push(DescriptionItem::new("Provider", provider.clone()));
    }
    if let Some(model) = &assessment.model_name {
        items.push(DescriptionItem::new("Model", model.clone()));
    }
    let metrics = assessment.metrics.iter().map(|metric| {
        DescriptionItem::new(metric.metric_id.clone(), metric.score.map_or_else(|| "Unknown".into(), |score| format!("{score} / 10")))
    }).collect::<Vec<_>>();
    html! {
        <section
            class="min-w-0 space-y-2 rounded-lg border border-line p-3"
            aria-label="Difficulty assessment"
            data-ui="refinement-difficulty-assessment"
        >
            <h4 class="text-sm font-semibold">{"Difficulty assessment"}</h4>
            <DescriptionList
                {items}
                density={DescriptionListDensity::Compact}
            />
            if !assessment.input_current {
                <p class="text-sm text-warning">{"This assessment is not bound to the current lexical input."}</p>
            }
            <div class="border-t border-line pt-2">
                <DescriptionList
                    items={metrics}
                    density={DescriptionListDensity::Compact}
                />
            </div>
            <DisclosurePanel
                summary={html! {
                <span class="text-sm font-medium">
                    {"Metric rationales and fingerprint"}
                </span>
            }}
                class={classes!("min-w-0", "border-t", "border-line")}
                summary_class={classes!("min-h-12", "lg:min-h-10", "cursor-pointer", "focus-visible:outline-2", "focus-visible:outline-accent")}
            >
                <dl class="min-w-0 space-y-2 pb-2 text-sm">
                    {for assessment.metrics.iter().map(|metric| html! {
                        <div
                            class="min-w-0"
                            key={metric.metric_id.clone()}
                        >
                            <dt class="font-medium">{metric.metric_id.clone()}</dt>
                            <dd class="text-muted [overflow-wrap:anywhere]">{metric.rationale.as_deref().unwrap_or("No rationale recorded")}</dd>
                        </div>
                    })}
                    if let Some(digest) = &assessment.input_sha256 {
                        <div class="min-w-0">
                            <dt class="font-medium">{"Input SHA-256"}</dt>
                            <dd class="select-text break-all text-xs text-muted">{digest.clone()}</dd>
                        </div>
                    }
                </dl>
            </DisclosurePanel>
        </section>
    }
}
