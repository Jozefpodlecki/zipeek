use crate::attributes::DataAttributes;
use yew::{Children, Classes, Html, Properties, classes, function_component, html};
use yew_icons::{Icon, IconData};

#[derive(Properties, PartialEq)]
pub struct DisclosurePanelProps {
    pub summary: Html,
    pub class: Classes,
    pub summary_class: Classes,
    #[prop_or_default]
    pub data: DataAttributes,
    pub children: Children,
}

#[function_component(DisclosurePanel)]
pub fn disclosure_panel(props: &DisclosurePanelProps) -> Html {
    props.data.apply(html! {
        <details class={classes!(props.class.clone(), "disclosure-panel")}>
            <summary class={classes!(props.summary_class.clone(), "flex", "items-center", "gap-2", "list-none", "[&::-webkit-details-marker]:hidden")}>
                <Icon
                    data={IconData::LUCIDE_CHEVRON_RIGHT}
                    width="16"
                    height="16"
                    class="disclosure-chevron shrink-0 motion-safe:transition-transform"
                />
                {props.summary.clone()}
            </summary>
            {for props.children.iter()}
        </details>
    })
}
