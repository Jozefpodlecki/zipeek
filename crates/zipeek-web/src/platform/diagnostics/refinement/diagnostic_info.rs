use zipeek_plugin_web::presentation::use_copy_diagnostics;
use yew::prelude::*;
use zipeek_ui::{button::CopyButton, overlay::InfoPopover};

#[derive(Properties, PartialEq)]
pub struct DiagnosticInfoProps {
    pub code: AttrValue,
    pub details: String,
}

#[function_component(DiagnosticInfo)]
pub fn diagnostic_info(props: &DiagnosticInfoProps) -> Html {
    let on_copy = use_copy_diagnostics(format!("{}\n{}", props.code, props.details));
    html! {
        <InfoPopover
            title="Diagnostics"
            label="Inspect diagnostic information"
        >
            <p class="text-xs text-muted">{props.code.clone()}</p>
            <pre class="whitespace-pre-wrap break-words text-xs">{&props.details}</pre>
            <CopyButton
                label="Copy diagnostics"
                {on_copy}
            />
        </InfoPopover>
    }
}
