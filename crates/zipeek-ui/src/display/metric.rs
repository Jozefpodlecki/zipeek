use crate::attributes::DataAttributes;
use crate::typography::Typography;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct MetricCardProps {
    pub label: AttrValue,
    pub value: AttrValue,
    #[prop_or_default]
    pub label_first: bool,
    #[prop_or_default]
    pub value_data: DataAttributes,
}

#[function_component(MetricCard)]
pub fn metric_card(props: &MetricCardProps) -> Html {
    html! {
        <div class="min-w-0">
            if props.label_first { <p class={Typography::Caption.class()}>{&props.label}</p> }
            {props.value_data.apply(html! {
                <p class={Typography::Metric.class()}>
                    {&props.value}
                </p>
            })}
            if !props.label_first { <p class={Typography::Caption.class()}>{&props.label}</p> }
        </div>
    }
}
