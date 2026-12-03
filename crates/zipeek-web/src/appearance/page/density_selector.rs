use yew::prelude::*;

use crate::appearance::manager::Density;

#[derive(Properties, PartialEq)]
pub(super) struct DensitySelectorProps {
    pub density: Density,
    pub on_select: Callback<Density>,
}

#[function_component(DensitySelector)]
pub(super) fn density_selector(props: &DensitySelectorProps) -> Html {
    html! {
        <div role="group" aria-label="Page layout density" class="flex rounded-xl border border-line bg-surface p-1">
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
                    <button key={density.key()} type="button" data-density={density.key()}
                        aria-pressed={selected.to_string()} {onclick} {class}>
                        {density.name()}
                    </button>
                }
            })}
        </div>
    }
}
