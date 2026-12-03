use yew::prelude::*;

use crate::appearance::{use_theme, use_theme_commands};

#[function_component(DisplayMode)]
pub fn display_mode() -> Html {
    let theme = use_theme();
    let theme_commands = use_theme_commands();

    let modes = [(false, "Light"), (true, "Dark")]
        .into_iter()
        .map(|(dark, name)| {
            let is_selected = theme.is_dark() == dark;
            let commands = theme_commands.clone();
            let onclick = Callback::from(move |_| {
                if !is_selected {
                    commands.toggle();
                }
            });
            let button_classes = classes!(
                "rounded-lg",
                "border",
                "px-5",
                "py-2",
                "text-sm",
                "focus-visible:outline-2",
                "focus-visible:outline-offset-2",
                "focus-visible:outline-accent",
                if is_selected {
                    "border-accent bg-accent-soft text-accent font-semibold"
                } else {
                    "border-line"
                },
            );
            html! {
                <button
                    key={name}
                    type="button"
                    aria-pressed={is_selected.to_string()}
                    class={button_classes}
                    {onclick}
                >
                    {name}
                </button>
            }
        });
    html! {
        <div class="border-t border-line pt-4">
            <h3 class="text-sm font-semibold">
                {"Display mode"}
            </h3>
            <p class="mt-1 text-xs text-muted">
                {"Changes only when you use this control or the top-bar switch."}
            </p>
            <div
                class="mt-3 flex gap-2"
                role="group"
                aria-label="Display mode"
            >
                {for modes}
            </div>
        </div>
    }
}
