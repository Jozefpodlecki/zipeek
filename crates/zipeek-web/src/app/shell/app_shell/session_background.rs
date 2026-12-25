use yew::prelude::*;

use crate::appearance::use_appearance;

#[function_component(SessionBackground)]
pub fn session_background() -> Html {
    let appearance = use_appearance();
    let source = format!("backgrounds/{}", appearance.preset.background());

    html! {
        <div
            data-practice-theme-background=""
            aria-hidden="true"
            class="pointer-events-none absolute inset-0 z-0 overflow-hidden"
        >
            <img
                src={source}
                alt=""
                class="h-full w-full object-cover opacity-65 transition-opacity duration-300 motion-reduce:transition-none"
            />
            <div class="absolute inset-0 bg-canvas/75" />
        </div>
    }
}
