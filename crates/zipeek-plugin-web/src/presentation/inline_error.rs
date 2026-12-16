use yew::prelude::*;
use zipeek_ui::feedback::InlineErrorView;

use super::technical_details::TechnicalDetails;

#[derive(Properties, PartialEq)]
pub struct InlineErrorProps {
    pub message: AttrValue,
    #[prop_or_default]
    pub description: Option<AttrValue>,
    pub code: &'static str,
    pub details: String,
    #[prop_or_default]
    pub on_retry: Option<Callback<MouseEvent>>,
}

#[function_component(InlineError)]
pub fn inline_error(props: &InlineErrorProps) -> Html {
    let details = html! {
        <TechnicalDetails
            code={props.code}
            details={props.details.clone()}
        />
    };
    html! { <InlineErrorView message={props.message.clone()} description={props.description.clone()}
    code={props.code} {details} on_retry={props.on_retry.clone()} /> }
}
