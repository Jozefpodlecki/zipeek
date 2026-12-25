use yew::prelude::*;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::navigation::Segment;

use zipeek_plugin_web::contexts::appearance::Density;

#[derive(Properties, PartialEq)]
pub struct DensitySelectorProps {
    pub density: Density,
    pub on_select: Callback<Density>,
}

#[function_component(DensitySelector)]
pub fn density_selector(props: &DensitySelectorProps) -> Html {
    html! {
        <div
            role="group"
            aria-label="Page layout density"
            class="flex rounded-xl border border-line bg-surface p-1"
        >
            {for Density::ALL.into_iter().map(|density| {
                let selected = density == props.density;
                let on_select = props.on_select.clone();
                let onclick = Callback::from(move |_: MouseEvent| on_select.emit(density));
                let class = classes!(
                    "rounded-lg", "px-4", "py-2", "text-sm", "font-medium", "transition-colors",
                    "focus-visible:outline-2", "focus-visible:outline-offset-2", "focus-visible:outline-accent",
                    if selected { "bg-brand-action text-white" } else { "text-muted hover:bg-raised" },
                );
                html! {
                    <Segment
                        key={density.key()}
                        selected={selected}
                        on_select={onclick}
                        class={class}
                        data={DataAttributes::default().with("data-density", density.key())}
                    >
                        <>{density.name()}</>
                    </Segment>
                }
            })}
        </div>
    }
}
