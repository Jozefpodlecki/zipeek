use crate::button::Button;
use crate::attributes::DataAttributes;
use crate::layout::DisclosurePanel;
use yew::prelude::*;
use yew_icons::{Icon, IconData};

#[derive(Properties, PartialEq)]
pub struct TechnicalDetailsViewProps {
    pub code: &'static str,
    pub details: String,
    pub on_copy: Callback<MouseEvent>,
}

#[function_component(TechnicalDetailsView)]
pub fn technical_details_view(props: &TechnicalDetailsViewProps) -> Html {
    html! {
        <DisclosurePanel class="w-full min-w-0 border-t border-line pt-3 text-left text-sm text-muted"
            data={DataAttributes::default().with("data-component", "technical-details")}
            summary_class="cursor-theme-pointer" summary={html! { {"Technical details"} }}>
            <div class="mt-2 flex flex-wrap items-center justify-between gap-2">
                <code class="text-xs">{props.code}</code>
                <Button
                    on_click={props.on_copy.clone()}
                    class="inline-flex min-h-10 items-center gap-2 rounded-lg border border-line px-3 text-xs text-ink hover:bg-raised focus-visible:outline-2 focus-visible:outline-accent"
                >
                    <Icon data={IconData::LUCIDE_COPY} width="16px" height="16px" />
                    {"Copy details"}
                </Button>
            </div>
            <pre class="mt-2 max-h-48 overflow-auto whitespace-pre-wrap break-all rounded-lg bg-raised p-3 text-xs" tabindex="0">
                {props.details.clone()}
            </pre>
        </DisclosurePanel>
    }
}
