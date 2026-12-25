use yew::prelude::*;

use crate::attributes::DataAttributes;

#[derive(Properties, PartialEq)]
pub struct LinearProgressProps {
    pub label: AttrValue,
    pub class: Classes,
    #[prop_or(AttrValue::from("100"))]
    pub maximum: AttrValue,
    #[prop_or_default]
    pub value: Option<AttrValue>,
    #[prop_or_default]
    pub value_text: Option<AttrValue>,
    #[prop_or_default]
    pub title: Option<AttrValue>,
    #[prop_or_default]
    pub tabindex: Option<AttrValue>,
    #[prop_or_default]
    pub data: DataAttributes,
    pub children: Children,
}

#[function_component(LinearProgress)]
pub fn linear_progress(props: &LinearProgressProps) -> Html {
    props.data.apply(html! {
        <div
            class={props.class.clone()}
            role="progressbar"
            aria-label={props.label.clone()}
            aria-valuemin="0"
            aria-valuemax={props.maximum.clone()}
            aria-valuenow={props.value.clone()}
            aria-valuetext={props.value_text.clone()}
            title={props.title.clone()}
            tabindex={props.tabindex.clone()}
        >
            {for props.children.iter()}
        </div>
    })
}

#[derive(Properties, PartialEq)]
pub struct ScaledProgressFillProps {
    pub fraction: f64,
    pub class: Classes,
}

#[function_component(ScaledProgressFill)]
pub fn scaled_progress_fill(props: &ScaledProgressFillProps) -> Html {
    let style = format!("transform: scaleX({:.6})", props.fraction);
    html! { <div class={props.class.clone()} {style} /> }
}
