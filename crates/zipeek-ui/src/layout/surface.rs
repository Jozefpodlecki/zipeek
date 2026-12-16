use super::{GridStyle, PanelStyle};
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct PanelProps {
    pub style: PanelStyle,
    pub children: Children,
}

#[function_component(Panel)]
pub fn panel(props: &PanelProps) -> Html {
    html! {
        <section class={props.style.class()}>
            {for props.children.iter()}
        </section>
    }
}

#[derive(Properties, PartialEq)]
pub struct ResponsiveGridProps {
    pub style: GridStyle,
    pub children: Children,
}

#[function_component(ResponsiveGrid)]
pub fn responsive_grid(props: &ResponsiveGridProps) -> Html {
    html! {
        <div class={props.style.class()}>
            {for props.children.iter()}
        </div>
    }
}
