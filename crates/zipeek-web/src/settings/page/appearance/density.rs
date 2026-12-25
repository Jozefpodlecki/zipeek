use yew::prelude::*;
use zipeek_ui::navigation::Segment;
use zipeek_ui::typography::Typography;

use crate::appearance::*;

#[function_component(LayoutDensity)]
pub fn layout_density() -> Html {
    let appearance = use_appearance();

    let densities = Density::ALL.into_iter().map(|density| {
        let selected = appearance.density == density;
        let change = appearance.select_density.clone();
        let onclick = Callback::from(move |_| change.emit(density));
        let button_classes = classes!(
            "rounded-lg",
            "min-h-11",
            "border",
            "px-4",
            "py-2",
            "text-sm",
            "focus-visible:outline-2",
            "focus-visible:outline-offset-2",
            "focus-visible:outline-accent",
            if selected {
                "border-accent bg-accent-soft text-accent font-semibold"
            } else {
                "border-line"
            },
        );
        html! {
            <Segment
                key={density.key()}
                selected={selected}
                class={button_classes}
                on_select={onclick}
            >
                <>{density.name()}</>
            </Segment>
        }
    });
    html! {
        <div class="border-t border-line pt-4">
            <h3 class={Typography::SmallHeading.class()}>
                {"Layout density"}
            </h3>
            <div
                class="mt-3 flex flex-wrap gap-2"
                role="group"
                aria-label="Layout density"
            >
                {for densities}
            </div>
        </div>
    }
}
